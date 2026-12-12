//! Own-inputs (framebuffer-fetch) subpass-form policy.
//!
//! An own-inputs pass reads its own colour attachment as an
//! input attachment. On Qualcomm's proprietary Vulkan driver
//! such a pass needs the two-subpass render-pass form even
//! with a single colour attachment: Adreno 830 hits the
//! FlexRender SYSMEM/GMEM split bug on single-colour,
//! single-sample, `LOAD_OP_LOAD` passes with low pixel
//! coverage, leaving uninitialized GMEM static inside
//! partial-update rects. The earlier threshold was two or
//! more colour attachments, from the same bug on Adreno 840.
//! (iDroid 89980ee, #890, GPL-3.0 oracle only; see
//! `docs/reference/idroid.md`, round 54.)
//!
//! Gate: two-subpass only when the driver is
//! `VK_DRIVER_ID_QUALCOMM_PROPRIETARY`, the pass is
//! single-sample, has no resolve attachments, reads its own
//! inputs, and has at least one colour attachment. MSAA,
//! resolve, zero-colour, and no-inputs passes keep the
//! single-subpass form, as does every other driver
//! (including Mesa Turnip on the same Adreno hardware).
//!
//! Call-site expectation: metal-compat has no own-input /
//! input-attachment path yet, so nothing calls this today.
//! When that path lands, render-pass construction must ask
//! [`decide_own_inputs_subpass_form`] once per pass shape,
//! with `driver_id` from
//! `VkPhysicalDeviceDriverProperties::driverID` (Vulkan 1.2
//! or `VK_KHR_driver_properties`), and apply the verdict
//! identically to the compat, begin, and resumed forms of
//! the pass so render-pass compatibility holds across them.
//! The decision is a pure function of the pass shape; cache
//! it with the render pass, not per draw.

/// `VK_DRIVER_ID_QUALCOMM_PROPRIETARY` (Vulkan 1.2
/// `VkDriverId`). The only driver the two-subpass gate
/// applies to.
pub const VK_DRIVER_ID_QUALCOMM_PROPRIETARY: u32 = 8;
/// `VK_DRIVER_ID_ARM_PROPRIETARY` (Vulkan 1.2 `VkDriverId`).
pub const VK_DRIVER_ID_ARM_PROPRIETARY: u32 = 9;
/// `VK_DRIVER_ID_MESA_TURNIP` (Vulkan 1.2 `VkDriverId`).
/// Turnip drives the same Adreno hardware as the Qualcomm
/// proprietary driver but does not take the two-subpass
/// form.
pub const VK_DRIVER_ID_MESA_TURNIP: u32 = 18;

/// The pass shape the subpass-form decision reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnInputsPass {
    /// `VkPhysicalDeviceDriverProperties::driverID` of the
    /// device the render pass is created on, as its raw
    /// `VkDriverId` value. Unknown values are not an error;
    /// they simply never take the two-subpass form.
    pub driver_id: u32,
    /// Sample count of the colour attachments. Single-sample
    /// is exactly 1; anything else (MSAA counts, and a
    /// degenerate 0) keeps the single-subpass form.
    pub sample_count: u32,
    /// Whether the pass carries any resolve attachments.
    pub has_resolve_attachments: bool,
    /// Whether the pass reads its own colour attachment(s)
    /// as input attachments (the framebuffer-fetch shape).
    pub reads_own_inputs: bool,
    /// Number of colour attachments in the pass.
    pub color_attachment_count: u32,
}

/// Which render-pass form an own-inputs pass is built with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubpassForm {
    /// One subpass; colour attachments are also the input
    /// attachments.
    SingleSubpass,
    /// Two subpasses, splitting the pass so the Qualcomm
    /// FlexRender SYSMEM/GMEM bug cannot leave uninitialized
    /// GMEM in partial-update rects.
    TwoSubpass,
}

/// Why a [`SubpassForm`] was chosen. For
/// [`SubpassForm::SingleSubpass`] this names the first gate
/// condition that failed, checked in the order: driver,
/// sample count, resolve attachments, own inputs, colour
/// attachment count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubpassFormReason {
    /// Qualcomm proprietary driver, single-sample, no
    /// resolve attachments, reads own inputs, at least one
    /// colour attachment: the FlexRender workaround applies.
    QualcommOwnInputs,
    /// Driver is not `VK_DRIVER_ID_QUALCOMM_PROPRIETARY`.
    NotQualcommProprietary,
    /// Sample count is not exactly 1 (MSAA).
    NotSingleSample,
    /// The pass has resolve attachments.
    HasResolveAttachments,
    /// The pass does not read its own inputs.
    NoOwnInputs,
    /// The pass has no colour attachments.
    NoColorAttachments,
}

/// A subpass-form verdict with its typed reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubpassFormDecision {
    pub form: SubpassForm,
    pub reason: SubpassFormReason,
}

impl SubpassFormDecision {
    fn single(reason: SubpassFormReason) -> Self {
        Self {
            form: SubpassForm::SingleSubpass,
            reason,
        }
    }

    /// Whether render-pass construction must build the
    /// two-subpass form.
    pub fn is_two_subpass(self) -> bool {
        self.form == SubpassForm::TwoSubpass
    }
}

/// Decide the subpass form for a pass that may read its own
/// inputs. See the module docs for the gate and the
/// call-site expectation.
pub fn decide_own_inputs_subpass_form(pass: &OwnInputsPass) -> SubpassFormDecision {
    if pass.driver_id != VK_DRIVER_ID_QUALCOMM_PROPRIETARY {
        return SubpassFormDecision::single(SubpassFormReason::NotQualcommProprietary);
    }
    if pass.sample_count != 1 {
        return SubpassFormDecision::single(SubpassFormReason::NotSingleSample);
    }
    if pass.has_resolve_attachments {
        return SubpassFormDecision::single(SubpassFormReason::HasResolveAttachments);
    }
    if !pass.reads_own_inputs {
        return SubpassFormDecision::single(SubpassFormReason::NoOwnInputs);
    }
    if pass.color_attachment_count == 0 {
        return SubpassFormDecision::single(SubpassFormReason::NoColorAttachments);
    }
    SubpassFormDecision {
        form: SubpassForm::TwoSubpass,
        reason: SubpassFormReason::QualcommOwnInputs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shape that takes the two-subpass form; each test
    /// below flips one field of it.
    fn gated() -> OwnInputsPass {
        OwnInputsPass {
            driver_id: VK_DRIVER_ID_QUALCOMM_PROPRIETARY,
            sample_count: 1,
            has_resolve_attachments: false,
            reads_own_inputs: true,
            color_attachment_count: 1,
        }
    }

    #[test]
    fn qualcomm_single_color_own_inputs_is_two_subpass() {
        let decision = decide_own_inputs_subpass_form(&gated());
        assert_eq!(decision.form, SubpassForm::TwoSubpass);
        assert_eq!(decision.reason, SubpassFormReason::QualcommOwnInputs);
        assert!(decision.is_two_subpass());
    }

    #[test]
    fn qualcomm_multi_color_own_inputs_is_two_subpass() {
        for count in [2, 4, 8] {
            let pass = OwnInputsPass {
                color_attachment_count: count,
                ..gated()
            };
            let decision = decide_own_inputs_subpass_form(&pass);
            assert_eq!(decision.form, SubpassForm::TwoSubpass, "count {count}");
            assert_eq!(decision.reason, SubpassFormReason::QualcommOwnInputs);
        }
    }

    #[test]
    fn msaa_is_single_subpass() {
        for sample_count in [2, 4, 8] {
            let pass = OwnInputsPass {
                sample_count,
                ..gated()
            };
            let decision = decide_own_inputs_subpass_form(&pass);
            assert_eq!(
                decision.form,
                SubpassForm::SingleSubpass,
                "samples {sample_count}"
            );
            assert_eq!(decision.reason, SubpassFormReason::NotSingleSample);
            assert!(!decision.is_two_subpass());
        }
    }

    #[test]
    fn resolve_attachments_are_single_subpass() {
        let pass = OwnInputsPass {
            has_resolve_attachments: true,
            ..gated()
        };
        let decision = decide_own_inputs_subpass_form(&pass);
        assert_eq!(decision.form, SubpassForm::SingleSubpass);
        assert_eq!(decision.reason, SubpassFormReason::HasResolveAttachments);
    }

    #[test]
    fn zero_color_attachments_is_single_subpass() {
        let pass = OwnInputsPass {
            color_attachment_count: 0,
            ..gated()
        };
        let decision = decide_own_inputs_subpass_form(&pass);
        assert_eq!(decision.form, SubpassForm::SingleSubpass);
        assert_eq!(decision.reason, SubpassFormReason::NoColorAttachments);
    }

    #[test]
    fn no_own_inputs_is_single_subpass() {
        let pass = OwnInputsPass {
            reads_own_inputs: false,
            ..gated()
        };
        let decision = decide_own_inputs_subpass_form(&pass);
        assert_eq!(decision.form, SubpassForm::SingleSubpass);
        assert_eq!(decision.reason, SubpassFormReason::NoOwnInputs);
    }

    #[test]
    fn other_drivers_are_single_subpass() {
        // Mesa Turnip on the same Adreno hardware, ARM
        // proprietary, and ids this policy does not know.
        for driver_id in [
            VK_DRIVER_ID_MESA_TURNIP,
            VK_DRIVER_ID_ARM_PROPRIETARY,
            0,
            999,
        ] {
            let pass = OwnInputsPass {
                driver_id,
                ..gated()
            };
            let decision = decide_own_inputs_subpass_form(&pass);
            assert_eq!(
                decision.form,
                SubpassForm::SingleSubpass,
                "driver {driver_id}"
            );
            assert_eq!(
                decision.reason,
                SubpassFormReason::NotQualcommProprietary,
                "driver {driver_id}"
            );
        }
    }

    #[test]
    fn driver_id_constants_match_vulkan() {
        // VkDriverId values from the Vulkan 1.2 spec; the
        // gate is meaningless if these drift.
        assert_eq!(VK_DRIVER_ID_QUALCOMM_PROPRIETARY, 8);
        assert_eq!(VK_DRIVER_ID_ARM_PROPRIETARY, 9);
        assert_eq!(VK_DRIVER_ID_MESA_TURNIP, 18);
    }
}
