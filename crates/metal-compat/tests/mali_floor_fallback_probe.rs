//! Probe gate for the Mali floor fallback
//! (`verify/mali-floor-fallback`): a Mali-G925 /
//! Dimensity 9400-shaped device without
//! `VK_EXT_robustness2` `nullDescriptor` passes the floor
//! through the named dummy-descriptor fallback instead of
//! failing outright, a device missing a still-required
//! feature fails regardless, native `nullDescriptor`
//! keeps the original verdict, and an R32Float blend
//! request on a non-blendable format yields a typed
//! fallback, never a silently broken pipeline. Semantics
//! follow wkbin/IpaBox d215306 (GPL-3.0, oracle only).

use metal_compat::driver_floor::{
    decide_driver, evaluate_floor, evaluate_format_blend, r32_float_blend_verdict,
    AttachmentFormat, BlendFormatSupport, BlendRefusal, BlendVerdict, DriverFeatures, DummyScope,
    EffectiveDriver, FloorFeature, FloorTier, NullDescriptorVerdict, UnboundResourceKind,
    DUMMY_BUFFER_BYTES, DUMMY_IMAGE_FORMAT,
};
use metal_compat::DriverChoice;

/// The Mali-G925 shape: core floor present, no
/// robustness2 (so no `nullDescriptor` and no
/// `robustImageAccess2`), no `logicOp`/`dualSrcBlend`,
/// R32Float attaches but does not blend, dummy resources
/// all viable.
fn mali_g925_features() -> DriverFeatures {
    DriverFeatures {
        null_descriptor: false,
        robust_image_access2: false,
        logic_op: false,
        dual_src_blend: false,
        ..DriverFeatures::full_floor()
    }
}

#[test]
fn mali_without_robustness2_passes_with_fallback_named() {
    let evaluation = evaluate_floor(&mali_g925_features());
    assert!(evaluation.meets_floor());
    assert!(evaluation.gpu_usable());
    assert!(evaluation.passes_with_fallback());
    assert!(evaluation.missing_required.is_empty());
    assert_eq!(evaluation.missing_names(), "");

    // The verdict names the fallback plan, kind by kind.
    let NullDescriptorVerdict::DummyFallback(plan) = &evaluation.null_descriptor else {
        panic!(
            "expected dummy fallback, got {:?}",
            evaluation.null_descriptor
        );
    };
    let token = plan.compact_token();
    for kind in [
        UnboundResourceKind::UniformBuffer,
        UnboundResourceKind::StorageBuffer,
        UnboundResourceKind::SampledImage,
        UnboundResourceKind::StorageImage,
        UnboundResourceKind::Sampler,
        UnboundResourceKind::CombinedImageSampler,
    ] {
        assert!(token.contains(kind.name()), "{token}");
        assert_eq!(plan.spec_for(kind).kind, kind);
    }
    // Sizes/formats: 16-byte zeroed buffers, 1x1 dummy
    // images, writable dummies private per draw so writes
    // are discarded like null-descriptor writes.
    let uniform = plan.spec_for(UnboundResourceKind::UniformBuffer);
    assert_eq!(uniform.buffer_bytes, DUMMY_BUFFER_BYTES);
    assert_eq!(uniform.scope, DummyScope::Shared);
    let storage = plan.spec_for(UnboundResourceKind::StorageBuffer);
    assert_eq!(storage.buffer_bytes, DUMMY_BUFFER_BYTES);
    assert_eq!(storage.scope, DummyScope::PerDrawPrivate);
    let sampled = plan.spec_for(UnboundResourceKind::SampledImage);
    assert_eq!(sampled.image_format, DUMMY_IMAGE_FORMAT);
    assert_eq!(sampled.image_extent, [1, 1, 1]);
    let storage_image = plan.spec_for(UnboundResourceKind::StorageImage);
    assert_eq!(storage_image.scope, DummyScope::PerDrawPrivate);
    assert_eq!(
        plan.spec_for(UnboundResourceKind::Sampler).sampler_state,
        "nearest-clamp"
    );

    // Selection keeps the system GPU driver.
    let decision = decide_driver(None, &evaluation, None);
    assert_eq!(decision.effective, EffectiveDriver::System);
    assert_eq!(decision.persist, Some(DriverChoice::System));
}

#[test]
fn missing_shader_int64_still_fails_despite_fallback() {
    let features = DriverFeatures {
        shader_int64: false,
        ..mali_g925_features()
    };
    let evaluation = evaluate_floor(&features);
    assert_eq!(evaluation.tier, FloorTier::BelowFloor);
    assert!(!evaluation.gpu_usable());
    assert!(!evaluation.passes_with_fallback());
    assert_eq!(evaluation.missing_required, vec![FloorFeature::ShaderInt64]);
    // The fallback itself was viable; shaderInt64 alone
    // gates the device.
    assert!(evaluation.null_descriptor.is_fallback());
    let decision = decide_driver(None, &evaluation, None);
    assert_eq!(decision.effective, EffectiveDriver::CpuFallback);
}

#[test]
fn native_null_descriptor_keeps_current_verdict() {
    let evaluation = evaluate_floor(&DriverFeatures::full_floor());
    assert!(evaluation.meets_floor());
    assert!(!evaluation.passes_with_fallback());
    assert_eq!(evaluation.null_descriptor, NullDescriptorVerdict::Native);
    assert_eq!(evaluation.null_descriptor.compact_token(), "native");
    assert!(evaluation.missing_required.is_empty());
}

#[test]
fn fallback_plus_small_tier_still_names_fallback() {
    // Layer output missing too: small tier, GPU usable,
    // fallback still named in the verdict.
    let features = DriverFeatures {
        shader_output_layer: false,
        ..mali_g925_features()
    };
    let evaluation = evaluate_floor(&features);
    assert_eq!(evaluation.tier, FloorTier::Small);
    assert!(evaluation.gpu_usable());
    assert!(evaluation.passes_with_fallback());
    assert_eq!(evaluation.missing_names(), "shaderOutputLayer");
}

#[test]
fn r32_float_blend_fallback_verdicts() {
    let mali = mali_g925_features();
    // Blend requested, format attaches but does not blend:
    // typed no-blend fallback.
    assert_eq!(
        r32_float_blend_verdict(&mali, true),
        BlendVerdict::FallbackNoBlend {
            format: AttachmentFormat::R32Float
        }
    );
    assert_eq!(
        r32_float_blend_verdict(&mali, true).compact_token(),
        "fallback-no-blend"
    );
    // No blend requested: supported as-is.
    assert_eq!(
        r32_float_blend_verdict(&mali, false),
        BlendVerdict::Supported {
            format: AttachmentFormat::R32Float,
            blend: false
        }
    );
    // A blendable alternate, when offered with queried
    // support, wins over no-blend.
    let verdict = evaluate_format_blend(
        AttachmentFormat::R32Float,
        mali.r32_float_blend_support,
        true,
        Some((
            AttachmentFormat::Rgba16Float,
            BlendFormatSupport {
                color_attachment: true,
                color_attachment_blend: true,
            },
        )),
    );
    assert_eq!(
        verdict,
        BlendVerdict::FallbackAlternateFormat {
            from: AttachmentFormat::R32Float,
            to: AttachmentFormat::Rgba16Float
        }
    );
    // Blendable R32Float: supported with blend.
    let blendable = DriverFeatures {
        r32_float_blend_support: BlendFormatSupport {
            color_attachment: true,
            color_attachment_blend: true,
        },
        ..mali
    };
    assert_eq!(
        r32_float_blend_verdict(&blendable, true),
        BlendVerdict::Supported {
            format: AttachmentFormat::R32Float,
            blend: true
        }
    );
    // No color attachment at all: typed refusal.
    let no_attach = DriverFeatures {
        r32_float_blend_support: BlendFormatSupport::default(),
        ..mali
    };
    assert_eq!(
        r32_float_blend_verdict(&no_attach, true),
        BlendVerdict::Refused {
            format: AttachmentFormat::R32Float,
            reason: BlendRefusal::NoColorAttachment
        }
    );
}
