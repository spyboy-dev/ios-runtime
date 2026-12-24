//! Foundation selector batch 4: the remaining uncovered
//! Foundation selectors on registered classes plus the
//! NS-prefixed classes the registry lists but the runtime did
//! not route yet.
//!
//! Every (class, selector) pair in `BATCH` is registered in
//! the Foundation ObjC registry, so dispatch finds it instead
//! of falling to an unknown-selector error. Handlers run in
//! three tiers:
//!
//! 1. Trivial real behavior where the receiver state is
//!    already modelled (NSString path/case operations,
//!    NSArray adding/joining, NSURL path edits, NSObject
//!    identity answers).
//! 2. Property storage: `setX:` stores the value on the
//!    receiver and `x` reads it back, so property pairs
//!    round-trip instead of dropping writes.
//! 3. Typed defaults inferred from the selector name:
//!    predicates answer NO, counts answer 0, setters and
//!    actions answer void, initializers answer the receiver,
//!    object factories answer a fresh instance of the class,
//!    everything else answers nil.
//!
//! The table is generated from the api-registry Foundation
//! selector list minus the selectors already covered by the
//! wave1 registrations, the NSObject basics, and inheritance.

use crate::{
    class_entry, method, FoundationError, FoundationObject, FoundationRuntime, FoundationValue,
    ObjectId,
};
use objc_runtime::ObjCClass;
use std::collections::HashSet;

/// (class, selector) pairs wired by this batch.
pub static BATCH: &[(&str, &str)] = &[
    ("NSAffineTransform", "append:"),
    ("NSAffineTransform", "concat"),
    ("NSAffineTransform", "initWithTransform:"),
    ("NSAffineTransform", "invert"),
    ("NSAffineTransform", "prepend:"),
    ("NSAffineTransform", "rotateByDegrees:"),
    ("NSAffineTransform", "rotateByRadians:"),
    ("NSAffineTransform", "scaleBy:"),
    ("NSAffineTransform", "scaleXBy:yBy:"),
    ("NSAffineTransform", "set"),
    ("NSAffineTransform", "transform"),
    ("NSAffineTransform", "transform:"),
    ("NSAffineTransform", "transformStruct"),
    ("NSAffineTransform", "translateXBy:yBy:"),
    ("NSAffineTransformStruct", "initWithM11:m12:m21:m22:tX:tY:"),
    ("NSAffineTransformStruct", "m11"),
    ("NSAffineTransformStruct", "m12"),
    ("NSAffineTransformStruct", "m21"),
    ("NSAffineTransformStruct", "m22"),
    ("NSAffineTransformStruct", "tX"),
    ("NSAffineTransformStruct", "tY"),
    ("NSAppleEventDescriptor", "aeDesc"),
    ("NSAppleEventDescriptor", "appleEventWithEventClass:eventID:targetDescriptor:returnID:transactionID:"),
    ("NSAppleEventDescriptor", "atIndex:"),
    ("NSAppleEventDescriptor", "attributeDescriptorForKeyword:"),
    ("NSAppleEventDescriptor", "booleanValue"),
    ("NSAppleEventDescriptor", "coerceToDescriptorType:"),
    ("NSAppleEventDescriptor", "currentProcess"),
    ("NSAppleEventDescriptor", "data"),
    ("NSAppleEventDescriptor", "dateValue"),
    ("NSAppleEventDescriptor", "descriptorType"),
    ("NSAppleEventDescriptor", "descriptorWithDescriptorType:bytes:length:"),
    ("NSAppleEventDescriptor", "descriptorWithDescriptorType:data:"),
    ("NSAppleEventDescriptor", "doubleValue"),
    ("NSAppleEventDescriptor", "enumCodeValue"),
    ("NSAppleEventDescriptor", "eventClass"),
    ("NSAppleEventDescriptor", "eventID"),
    ("NSAppleEventDescriptor", "fileURLValue"),
    ("NSAppleEventDescriptor", "forKeyword:"),
    ("NSAppleEventDescriptor", "initWithAEDescNoCopy:"),
    ("NSAppleEventDescriptor", "initWithAeDescNoCopy:"),
    ("NSAppleEventDescriptor", "initWithApplicationURL:"),
    ("NSAppleEventDescriptor", "initWithBoolean:"),
    ("NSAppleEventDescriptor", "initWithBundleIdentifier:"),
    ("NSAppleEventDescriptor", "initWithDate:"),
    ("NSAppleEventDescriptor", "initWithDescriptorType:bytes:length:"),
    ("NSAppleEventDescriptor", "initWithDescriptorType:data:"),
    ("NSAppleEventDescriptor", "initWithDouble:"),
    ("NSAppleEventDescriptor", "initWithEnumCode:"),
    ("NSAppleEventDescriptor", "initWithEventClass:eventID:targetDescriptor:returnID:transactionID:"),
    ("NSAppleEventDescriptor", "initWithFileURL:"),
    ("NSAppleEventDescriptor", "initWithInt32:"),
    ("NSAppleEventDescriptor", "initWithListDescriptor:"),
    ("NSAppleEventDescriptor", "initWithProcessIdentifier:"),
    ("NSAppleEventDescriptor", "initWithRecordDescriptor:"),
    ("NSAppleEventDescriptor", "initWithString:"),
    ("NSAppleEventDescriptor", "initWithTypeCode:"),
    ("NSAppleEventDescriptor", "insert:at:"),
    ("NSAppleEventDescriptor", "int32Value"),
    ("NSAppleEventDescriptor", "isRecordDescriptor"),
    ("NSAppleEventDescriptor", "keywordForDescriptorAt:"),
    ("NSAppleEventDescriptor", "list"),
    ("NSAppleEventDescriptor", "null"),
    ("NSAppleEventDescriptor", "numberOfItems"),
    ("NSAppleEventDescriptor", "paramDescriptorForKeyword:"),
    ("NSAppleEventDescriptor", "record"),
    ("NSAppleEventDescriptor", "removeAt:"),
    ("NSAppleEventDescriptor", "removeParamDescriptorWithKeyword:"),
    ("NSAppleEventDescriptor", "removeWithKeyword:"),
    ("NSAppleEventDescriptor", "returnID"),
    ("NSAppleEventDescriptor", "sendEventOptions:timeout:"),
    ("NSAppleEventDescriptor", "setAttribute:forKeyword:"),
    ("NSAppleEventDescriptor", "setDescriptor:forKeyword:"),
    ("NSAppleEventDescriptor", "setParam:forKeyword:"),
    ("NSAppleEventDescriptor", "stringValue"),
    ("NSAppleEventDescriptor", "transactionID"),
    ("NSAppleEventDescriptor", "typeCodeValue"),
    ("NSAppleEventManager", "appleEventForSuspensionID:"),
    ("NSAppleEventManager", "currentAppleEvent"),
    ("NSAppleEventManager", "currentReplyAppleEvent"),
    ("NSAppleEventManager", "dispatchRawAppleEvent:withRawReply:handlerRefCon:"),
    ("NSAppleEventManager", "removeEventHandlerForEventClass:andEventID:"),
    ("NSAppleEventManager", "replyAppleEventForSuspensionID:"),
    ("NSAppleEventManager", "resumeWithSuspensionID:"),
    ("NSAppleEventManager", "setCurrentAppleEventAndReplyEventWithSuspensionID:"),
    ("NSAppleEventManager", "setEventHandler:andSelector:forEventClass:andEventID:"),
    ("NSAppleEventManager", "shared"),
    ("NSAppleEventManager", "suspendCurrentAppleEvent"),
    ("NSAppleScript", "compileAndReturnError:"),
    ("NSAppleScript", "errorAppName"),
    ("NSAppleScript", "errorBriefMessage"),
    ("NSAppleScript", "errorMessage"),
    ("NSAppleScript", "errorNumber"),
    ("NSAppleScript", "errorRange"),
    ("NSAppleScript", "executeAndReturnError:"),
    ("NSAppleScript", "executeAppleEvent:error:"),
    ("NSAppleScript", "initWithContentsOf:error:"),
    ("NSAppleScript", "initWithContentsOfURL:error:"),
    ("NSAppleScript", "initWithSource:"),
    ("NSAppleScript", "isCompiled"),
    ("NSAppleScript", "richTextSource"),
    ("NSAppleScript", "source"),
    ("NSArchiver", "archiverData"),
    ("NSArchiver", "classNameEncodedForTrueClassName:"),
    ("NSArchiver", "encodeClassName:intoClassName:"),
    ("NSArchiver", "encodeConditionalObject:"),
    ("NSArchiver", "ids"),
    ("NSArchiver", "initWithForWritingWith:"),
    ("NSArchiver", "initWithForWritingWithMutableData:"),
    ("NSArchiver", "map"),
    ("NSArchiver", "mdata"),
    ("NSArchiver", "pointerTable"),
    ("NSArchiver", "replace:with:"),
    ("NSArchiver", "replacementTable"),
    ("NSArchiver", "reserved"),
    ("NSArchiver", "stringTable"),
    ("NSArray", "addObserver:forKeyPath:options:context:"),
    ("NSArray", "addObserver:toObjectsAt:forKeyPath:options:context:"),
    ("NSArray", "adding:"),
    ("NSArray", "addingObjectsFrom:"),
    ("NSArray", "arrayByApplyingDifference:"),
    ("NSArray", "componentsJoinedBy:"),
    ("NSArray", "contains:"),
    ("NSArray", "differenceFromArray:withOptions:usingEquivalenceTest:"),
    ("NSArray", "enumerateObjects:"),
    ("NSArray", "enumerateObjectsAt:options:using:"),
    ("NSArray", "enumerateObjectsOptions:using:"),
    ("NSArray", "filteredUsing:"),
    ("NSArray", "firstObjectCommonWith:"),
    ("NSArray", "indexOf:"),
    ("NSArray", "indexOf:in:"),
    ("NSArray", "indexOf:inSortedRange:options:usingComparator:"),
    ("NSArray", "indexOfObjectAt:options:passingTest:"),
    ("NSArray", "indexOfObjectAtIndexes:options:passingTest:"),
    ("NSArray", "indexOfObjectIdenticalTo:in:"),
    ("NSArray", "indexOfObjectOptions:passingTest:"),
    ("NSArray", "indexesOfObjectsAt:options:passingTest:"),
    ("NSArray", "indexesOfObjectsAtIndexes:options:passingTest:"),
    ("NSArray", "indexesOfObjectsOptions:passingTest:"),
    ("NSArray", "initWithCoder:"),
    ("NSArray", "initWithContentsOf:"),
    ("NSArray", "initWithContentsOf:error:"),
    ("NSArray", "initWithContentsOfURL:error:"),
    ("NSArray", "initWithObject:"),
    ("NSArray", "isEqualTo:"),
    ("NSArray", "objectAt:"),
    ("NSArray", "objectsAt:"),
    ("NSArray", "removeObserver:forKeyPath:"),
    ("NSArray", "removeObserver:forKeyPath:context:"),
    ("NSArray", "removeObserver:fromObjectsAt:forKeyPath:"),
    ("NSArray", "removeObserver:fromObjectsAt:forKeyPath:context:"),
    ("NSArray", "shuffled"),
    ("NSArray", "shuffledUsing:"),
    ("NSArray", "sortedArray:context:"),
    ("NSArray", "sortedArray:context:hint:"),
    ("NSArray", "sortedArrayComparator:"),
    ("NSArray", "sortedArrayHint"),
    ("NSArray", "sortedArrayOptions:usingComparator:"),
    ("NSArray", "sortedArrayUsing:"),
    ("NSArray", "subarrayWith:"),
    ("NSArray", "subscript:"),
    ("NSArray", "writeTo:"),
    ("NSArray", "writeTo:atomically:"),
    ("NSAssertionHandler", "current"),
    ("NSAttributedString", "accessibilityAlignment"),
    ("NSAttributedString", "accessibilityAnnotationTextAttribute"),
    ("NSAttributedString", "accessibilityAttachment"),
    ("NSAttributedString", "accessibilityAutocorrected"),
    ("NSAttributedString", "accessibilityBackgroundColor"),
    ("NSAttributedString", "accessibilityCustomText"),
    ("NSAttributedString", "accessibilityFont"),
    ("NSAttributedString", "accessibilityFontBoldAttribute"),
    ("NSAttributedString", "accessibilityFontItalicAttribute"),
    ("NSAttributedString", "accessibilityForegroundColor"),
    ("NSAttributedString", "accessibilityLanguage"),
    ("NSAttributedString", "accessibilityLink"),
    ("NSAttributedString", "accessibilityListItemIndex"),
    ("NSAttributedString", "accessibilityListItemLevel"),
    ("NSAttributedString", "accessibilityListItemPrefix"),
    ("NSAttributedString", "accessibilityMarkedMisspelled"),
    ("NSAttributedString", "accessibilityMisspelled"),
    ("NSAttributedString", "accessibilityShadow"),
    ("NSAttributedString", "accessibilitySpeechAnnouncementPriority"),
    ("NSAttributedString", "accessibilitySpeechIPANotation"),
    ("NSAttributedString", "accessibilitySpeechLanguage"),
    ("NSAttributedString", "accessibilitySpeechPitch"),
    ("NSAttributedString", "accessibilitySpeechPunctuation"),
    ("NSAttributedString", "accessibilitySpeechQueueAnnouncement"),
    ("NSAttributedString", "accessibilitySpeechSpellOut"),
    ("NSAttributedString", "accessibilityStrikethrough"),
    ("NSAttributedString", "accessibilityStrikethroughColor"),
    ("NSAttributedString", "accessibilitySuperscript"),
    ("NSAttributedString", "accessibilityTextCustom"),
    ("NSAttributedString", "accessibilityTextHeadingLevel"),
    ("NSAttributedString", "accessibilityUnderline"),
    ("NSAttributedString", "accessibilityUnderlineColor"),
    ("NSAttributedString", "adaptiveImageGlyph"),
    ("NSAttributedString", "agreeWithArgument"),
    ("NSAttributedString", "agreeWithConcept"),
    ("NSAttributedString", "alternateDescription"),
    ("NSAttributedString", "attachment"),
    ("NSAttributedString", "attribute:at:effectiveRange:"),
    ("NSAttributedString", "attribute:at:longestEffectiveRange:in:"),
    ("NSAttributedString", "attributedStringByInflectingString"),
    ("NSAttributedString", "attributedSubstringFrom:"),
    ("NSAttributedString", "attributesAt:effectiveRange:"),
    ("NSAttributedString", "attributesAt:longestEffectiveRange:in:"),
    ("NSAttributedString", "backgroundColor"),
    ("NSAttributedString", "baseURL"),
    ("NSAttributedString", "baselineOffset"),
    ("NSAttributedString", "boundingRectWith:options:"),
    ("NSAttributedString", "boundingRectWith:options:context:"),
    ("NSAttributedString", "characterEncoding"),
    ("NSAttributedString", "characterShapeAttributeName"),
    ("NSAttributedString", "containsAttachments"),
    ("NSAttributedString", "containsAttachmentsIn:"),
    ("NSAttributedString", "cursor"),
    ("NSAttributedString", "dataFrom:documentAttributes:"),
    ("NSAttributedString", "defaultAttributes"),
    ("NSAttributedString", "docFormatFrom:documentAttributes:"),
    ("NSAttributedString", "documentType"),
    ("NSAttributedString", "doubleClickAt:"),
    ("NSAttributedString", "drawAt:"),
    ("NSAttributedString", "drawIn:"),
    ("NSAttributedString", "drawWith:options:"),
    ("NSAttributedString", "drawWith:options:context:"),
    ("NSAttributedString", "enumerateAttribute:in:options:using:"),
    ("NSAttributedString", "enumerateAttributesIn:options:using:"),
    ("NSAttributedString", "excludedElements"),
    ("NSAttributedString", "expansion"),
    ("NSAttributedString", "fileType"),
    ("NSAttributedString", "fileWrapperFrom:documentAttributes:"),
    ("NSAttributedString", "font"),
    ("NSAttributedString", "fontAttributesIn:"),
    ("NSAttributedString", "foregroundColor"),
    ("NSAttributedString", "glyphInfo"),
    ("NSAttributedString", "imageURL"),
    ("NSAttributedString", "inflecting"),
    ("NSAttributedString", "inflectionAlternative"),
    ("NSAttributedString", "inflectionRule"),
    ("NSAttributedString", "initWithAdaptiveImageGlyph:attributes:"),
    ("NSAttributedString", "initWithAttachment:"),
    ("NSAttributedString", "initWithAttachment:attributes:"),
    ("NSAttributedString", "initWithContentsOf:options:baseURL:"),
    ("NSAttributedString", "initWithContentsOfMarkdownFileAtURL:options:baseURL:error:"),
    ("NSAttributedString", "initWithData:options:documentAttributes:"),
    ("NSAttributedString", "initWithDocFormat:documentAttributes:"),
    ("NSAttributedString", "initWithFileURL:options:documentAttributes:"),
    ("NSAttributedString", "initWithFormat:options:locale:"),
    ("NSAttributedString", "initWithFormat:options:locale:arguments:"),
    ("NSAttributedString", "initWithFormat:options:locale:context:"),
    ("NSAttributedString", "initWithFormat:options:locale:context:arguments:"),
    ("NSAttributedString", "initWithHTML:baseURL:documentAttributes:"),
    ("NSAttributedString", "initWithHTML:documentAttributes:"),
    ("NSAttributedString", "initWithHTML:options:documentAttributes:"),
    ("NSAttributedString", "initWithMarkdown:options:baseURL:"),
    ("NSAttributedString", "initWithMarkdown:options:baseURL:error:"),
    ("NSAttributedString", "initWithMarkdownString:options:baseURL:error:"),
    ("NSAttributedString", "initWithPasteboardPropertyList:ofType:"),
    ("NSAttributedString", "initWithPath:documentAttributes:"),
    ("NSAttributedString", "initWithRTF:documentAttributes:"),
    ("NSAttributedString", "initWithRTFD:documentAttributes:"),
    ("NSAttributedString", "initWithRTFDFileWrapper:documentAttributes:"),
    ("NSAttributedString", "initWithRawValue:"),
    ("NSAttributedString", "initWithURL:documentAttributes:"),
    ("NSAttributedString", "initWithURL:options:documentAttributes:"),
    ("NSAttributedString", "inlinePresentationIntent"),
    ("NSAttributedString", "isEqualTo:"),
    ("NSAttributedString", "itemNumberIn:at:"),
    ("NSAttributedString", "kern"),
    ("NSAttributedString", "languageIdentifier"),
    ("NSAttributedString", "ligature"),
    ("NSAttributedString", "lineBreakBefore:within:"),
    ("NSAttributedString", "lineBreakByHyphenatingBefore:within:"),
    ("NSAttributedString", "link"),
    ("NSAttributedString", "listItemDelimiter"),
    ("NSAttributedString", "loadFromHTMLData:options:completionHandler:"),
    ("NSAttributedString", "loadFromHTMLFileURL:options:completionHandler:"),
    ("NSAttributedString", "loadFromHTMLRequest:options:completionHandler:"),
    ("NSAttributedString", "loadFromHTMLString:options:completionHandler:"),
    ("NSAttributedString", "localizedAttributedStringWithFormat:"),
    ("NSAttributedString", "localizedAttributedStringWithFormat:context:"),
    ("NSAttributedString", "localizedAttributedStringWithFormat:options:"),
    ("NSAttributedString", "localizedAttributedStringWithFormat:options:context:"),
    ("NSAttributedString", "localizedNumberFormat"),
    ("NSAttributedString", "markdownSourcePosition"),
    ("NSAttributedString", "markedClauseSegment"),
    ("NSAttributedString", "morphology"),
    ("NSAttributedString", "nextWordFrom:forward:"),
    ("NSAttributedString", "obliqueness"),
    ("NSAttributedString", "paragraphStyle"),
    ("NSAttributedString", "possessorMorphology"),
    ("NSAttributedString", "prefersRTFDIn:"),
    ("NSAttributedString", "prefixSpaces"),
    ("NSAttributedString", "presentationIntentAttributeName"),
    ("NSAttributedString", "rangeOf:at:"),
    ("NSAttributedString", "readAccessURL"),
    ("NSAttributedString", "referentConcept"),
    ("NSAttributedString", "replacementIndex"),
    ("NSAttributedString", "rtfFrom:documentAttributes:"),
    ("NSAttributedString", "rtfdFileWrapperFrom:documentAttributes:"),
    ("NSAttributedString", "rtfdFrom:documentAttributes:"),
    ("NSAttributedString", "rulerAttributesIn:"),
    ("NSAttributedString", "shadow"),
    ("NSAttributedString", "size"),
    ("NSAttributedString", "sourceTextScaling"),
    ("NSAttributedString", "spellingState"),
    ("NSAttributedString", "strikethroughColor"),
    ("NSAttributedString", "strikethroughStyle"),
    ("NSAttributedString", "strokeColor"),
    ("NSAttributedString", "strokeWidth"),
    ("NSAttributedString", "suggestionHighlight"),
    ("NSAttributedString", "superscript"),
    ("NSAttributedString", "targetTextScaling"),
    ("NSAttributedString", "textAlternatives"),
    ("NSAttributedString", "textEffect"),
    ("NSAttributedString", "textEncodingName"),
    ("NSAttributedString", "textFileTypes"),
    ("NSAttributedString", "textHighlightColorScheme"),
    ("NSAttributedString", "textHighlightStyle"),
    ("NSAttributedString", "textItemTag"),
    ("NSAttributedString", "textPasteboardTypes"),
    ("NSAttributedString", "textSizeMultiplier"),
    ("NSAttributedString", "textTypes"),
    ("NSAttributedString", "textUnfilteredFileTypes"),
    ("NSAttributedString", "textUnfilteredPasteboardTypes"),
    ("NSAttributedString", "textUnfilteredTypes"),
    ("NSAttributedString", "timeout"),
    ("NSAttributedString", "toolTip"),
    ("NSAttributedString", "tracking"),
    ("NSAttributedString", "underlineColor"),
    ("NSAttributedString", "underlineStyle"),
    ("NSAttributedString", "urlAt:effectiveRange:"),
    ("NSAttributedString", "usesScreenFontsDocumentAttribute"),
    ("NSAttributedString", "verticalGlyphForm"),
    ("NSAttributedString", "webPreferences"),
    ("NSAttributedString", "webResourceLoadDelegate"),
    ("NSAttributedString", "writingDirection"),
    ("NSAttributedString", "writingToolsExclusionAttributeName"),
    ("NSAttributedStringFormattingContextKey", "inflectionConceptsKey"),
    ("NSAttributedStringFormattingContextKey", "initWithRawValue:"),
    ("NSAttributedStringMarkdownParsingOptions", "allowsExtendedAttributes"),
    ("NSAttributedStringMarkdownParsingOptions", "appliesSourcePositionAttributes"),
    ("NSAttributedStringMarkdownParsingOptions", "failurePolicy"),
    ("NSAttributedStringMarkdownParsingOptions", "interpretedSyntax"),
    ("NSAttributedStringMarkdownParsingOptions", "languageCode"),
    ("NSAttributedStringMarkdownParsingOptions", "setAllowsExtendedAttributes:"),
    ("NSAttributedStringMarkdownParsingOptions", "setAppliesSourcePositionAttributes:"),
    ("NSAttributedStringMarkdownParsingOptions", "setFailurePolicy:"),
    ("NSAttributedStringMarkdownParsingOptions", "setInterpretedSyntax:"),
    ("NSAttributedStringMarkdownParsingOptions", "setLanguageCode:"),
    ("NSAttributedStringMarkdownSourcePosition", "endColumn"),
    ("NSAttributedStringMarkdownSourcePosition", "endLine"),
    ("NSAttributedStringMarkdownSourcePosition", "initWithStartLine:startColumn:endLine:endColumn:"),
    ("NSAttributedStringMarkdownSourcePosition", "rangeInString:"),
    ("NSAttributedStringMarkdownSourcePosition", "startColumn"),
    ("NSAttributedStringMarkdownSourcePosition", "startLine"),
    ("NSAutoreleasePool", "addObject:"),
    ("NSAutoreleasePool", "showPools"),
    ("NSBackgroundActivityScheduler", "deferred"),
    ("NSBackgroundActivityScheduler", "finished"),
    ("NSBackgroundActivityScheduler", "identifier"),
    ("NSBackgroundActivityScheduler", "initWithIdentifier:"),
    ("NSBackgroundActivityScheduler", "interval"),
    ("NSBackgroundActivityScheduler", "invalidate"),
    ("NSBackgroundActivityScheduler", "qualityOfService"),
    ("NSBackgroundActivityScheduler", "repeats"),
    ("NSBackgroundActivityScheduler", "schedule:"),
    ("NSBackgroundActivityScheduler", "shouldDefer"),
    ("NSBackgroundActivityScheduler", "tolerance"),
    ("NSBinarySearchingOptions", "firstEqual"),
    ("NSBinarySearchingOptions", "initWithRawValue:"),
    ("NSBinarySearchingOptions", "insertionIndex"),
    ("NSBinarySearchingOptions", "lastEqual"),
    ("NSBundle", "URLForAuxiliaryExecutable:"),
    ("NSBundle", "URLForResource:withExtension:subdirectory:inBundleWithURL:"),
    ("NSBundle", "URLForResource:withExtension:subdirectory:localization:"),
    ("NSBundle", "URLsForResourcesWithExtension:subdirectory:inBundleWithURL:"),
    ("NSBundle", "URLsForResourcesWithExtension:subdirectory:localization:"),
    ("NSBundle", "executableArchitectures"),
    ("NSBundle", "initWithPath:"),
    ("NSBundle", "initWithURL:"),
    ("NSBundle", "loaded"),
    ("NSBundle", "localizedInfoDictionary"),
    ("NSBundle", "pathForAuxiliaryExecutable:"),
    ("NSBundle", "pathForResource:ofType:inDirectory:forLocalization:"),
    ("NSBundle", "pathsForResourcesOfType:inDirectory:forLocalization:"),
    ("NSBundle", "preferredLocalizationsFromArray:"),
    ("NSBundle", "preferredLocalizationsFromArray:forPreferences:"),
    ("NSBundle", "preservationPriorityForTag:"),
    ("NSBundle", "setPreservationPriority:forTags:"),
    ("NSBundleResourceRequest", "beginAccessingResourcesCompletionHandler:"),
    ("NSBundleResourceRequest", "conditionallyBeginAccessingResourcesCompletionHandler:"),
    ("NSBundleResourceRequest", "initWithTags:bundle:"),
    ("NSByteCountFormatter", "adaptive"),
    ("NSByteCountFormatter", "stringFromMeasurement:"),
    ("NSByteCountFormatter", "stringFromMeasurement:countStyle:"),
    ("NSCacheDelegate", "cache:willEvictObject:"),
    ("NSCalendar", "amSymbol"),
    ("NSCalendar", "autoupdatingCurrent"),
    ("NSCalendar", "buddhist"),
    ("NSCalendar", "chinese"),
    ("NSCalendar", "compare:to:toUnitGranularity:"),
    ("NSCalendar", "component:from:"),
    ("NSCalendar", "components:from:"),
    ("NSCalendar", "components:from:to:options:"),
    ("NSCalendar", "components:fromDateComponents:toDateComponents:options:"),
    ("NSCalendar", "componentsIn:from:"),
    ("NSCalendar", "componentsInTimeZone:fromDate:"),
    ("NSCalendar", "coptic"),
    ("NSCalendar", "current"),
    ("NSCalendar", "date:matchesComponents:"),
    ("NSCalendar", "dateByAdding:to:options:"),
    ("NSCalendar", "dateByAdding:value:to:options:"),
    ("NSCalendar", "dateBySettingHour:minute:second:of:options:"),
    ("NSCalendar", "dateBySettingUnit:value:of:options:"),
    ("NSCalendar", "dateEra:year:month:day:hour:minute:second:nanosecond:"),
    ("NSCalendar", "dateEra:yearForWeekOfYear:weekOfYear:weekday:hour:minute:second:nanosecond:"),
    ("NSCalendar", "dateFrom:"),
    ("NSCalendar", "enumerateDatesStartingAfter:matching:options:using:"),
    ("NSCalendar", "ethiopicAmeteAlem"),
    ("NSCalendar", "ethiopicAmeteMihret"),
    ("NSCalendar", "getEra:year:month:day:from:"),
    ("NSCalendar", "getEra:year:month:day:fromDate:"),
    ("NSCalendar", "getEra:yearForWeekOfYear:weekOfYear:weekday:from:"),
    ("NSCalendar", "getEra:yearForWeekOfYear:weekOfYear:weekday:fromDate:"),
    ("NSCalendar", "getHour:minute:second:nanosecond:from:"),
    ("NSCalendar", "getHour:minute:second:nanosecond:fromDate:"),
    ("NSCalendar", "gregorian"),
    ("NSCalendar", "hebrew"),
    ("NSCalendar", "indian"),
    ("NSCalendar", "initWithIdentifier:"),
    ("NSCalendar", "isDate:equalTo:toUnitGranularity:"),
    ("NSCalendar", "isDate:inSameDayAs:"),
    ("NSCalendar", "isDate:inSameDayAsDate:"),
    ("NSCalendar", "islamic"),
    ("NSCalendar", "islamicCivil"),
    ("NSCalendar", "islamicUmmAlQura"),
    ("NSCalendar", "japanese"),
    ("NSCalendar", "matchFirst"),
    ("NSCalendar", "matchLast"),
    ("NSCalendar", "matchNextTime"),
    ("NSCalendar", "matchNextTimePreservingSmallerUnits"),
    ("NSCalendar", "matchPreviousTimePreservingSmallerUnits"),
    ("NSCalendar", "matchStrictly"),
    ("NSCalendar", "maximumRangeOf:"),
    ("NSCalendar", "maximumRangeOfUnit:"),
    ("NSCalendar", "minimumRangeOf:"),
    ("NSCalendar", "minimumRangeOfUnit:"),
    ("NSCalendar", "nextDateAfter:matching:options:"),
    ("NSCalendar", "nextDateAfter:matching:value:options:"),
    ("NSCalendar", "nextDateAfter:matchingHour:minute:second:options:"),
    ("NSCalendar", "nextWeekendStart:interval:options:after:"),
    ("NSCalendar", "ordinalityOf:in:for:"),
    ("NSCalendar", "persian"),
    ("NSCalendar", "pmSymbol"),
    ("NSCalendar", "rangeOf:in:for:"),
    ("NSCalendar", "rangeOf:start:interval:for:"),
    ("NSCalendar", "rangeOfWeekendStart:interval:containing:"),
    ("NSCalendar", "rangeOfWeekendStartDate:interval:containingDate:"),
    ("NSCalendar", "republicOfChina"),
    ("NSCalendar", "searchBackwards"),
    ("NSCalendar", "startOfDayFor:"),
    ("NSCalendar", "weekOfYear"),
    ("NSCalendar", "wrapComponents"),
    ("NSCalendarDate", "calendarDate"),
    ("NSCalendarDate", "calendarFormat"),
    ("NSCalendarDate", "dateByAddingYears:months:days:hours:minutes:seconds:"),
    ("NSCalendarDate", "dateWithString:calendarFormat:"),
    ("NSCalendarDate", "dateWithString:calendarFormat:locale:"),
    ("NSCalendarDate", "dateWithYear:month:day:hour:minute:second:timeZone:"),
    ("NSCalendarDate", "dayOfCommonEra"),
    ("NSCalendarDate", "dayOfMonth"),
    ("NSCalendarDate", "dayOfWeek"),
    ("NSCalendarDate", "dayOfYear"),
    ("NSCalendarDate", "descriptionWithCalendarFormat:"),
    ("NSCalendarDate", "descriptionWithCalendarFormat:locale:"),
    ("NSCalendarDate", "hourOfDay"),
    ("NSCalendarDate", "initWithString:"),
    ("NSCalendarDate", "initWithString:calendarFormat:"),
    ("NSCalendarDate", "initWithString:calendarFormat:locale:"),
    ("NSCalendarDate", "initWithYear:month:day:hour:minute:second:timeZone:"),
    ("NSCalendarDate", "minuteOfHour"),
    ("NSCalendarDate", "monthOfYear"),
    ("NSCalendarDate", "refCount"),
    ("NSCalendarDate", "secondOfMinute"),
    ("NSCalendarDate", "setCalendarFormat:"),
    ("NSCalendarDate", "setTimeZone:"),
    ("NSCalendarDate", "timeZone"),
    ("NSCalendarDate", "yearOfCommonEra"),
    ("NSCalendarDate", "years:months:days:hours:minutes:seconds:sinceDate:"),
    ("NSCharacterSet", "alphanumerics"),
    ("NSCharacterSet", "capitalizedLetters"),
    ("NSCharacterSet", "controlCharacters"),
    ("NSCharacterSet", "decimalDigits"),
    ("NSCharacterSet", "decomposables"),
    ("NSCharacterSet", "illegalCharacters"),
    ("NSCharacterSet", "initWithCharactersIn:"),
    ("NSCharacterSet", "initWithContentsOfFile:"),
    ("NSCharacterSet", "inverted"),
    ("NSCharacterSet", "isSupersetOf:"),
    ("NSCharacterSet", "letters"),
    ("NSCharacterSet", "lowercaseLetters"),
    ("NSCharacterSet", "newlines"),
    ("NSCharacterSet", "nonBaseCharacters"),
    ("NSCharacterSet", "punctuationCharacters"),
    ("NSCharacterSet", "symbols"),
    ("NSCharacterSet", "uppercaseLetters"),
    ("NSCharacterSet", "urlFragmentAllowed"),
    ("NSCharacterSet", "urlHostAllowed"),
    ("NSCharacterSet", "urlPasswordAllowed"),
    ("NSCharacterSet", "urlPathAllowed"),
    ("NSCharacterSet", "urlQueryAllowed"),
    ("NSCharacterSet", "urlUserAllowed"),
    ("NSCharacterSet", "whitespaces"),
    ("NSCharacterSet", "whitespacesAndNewlines"),
    ("NSClassDescription", "attributeKeys"),
    ("NSClassDescription", "initWithFor:"),
    ("NSClassDescription", "initWithForClass:"),
    ("NSClassDescription", "invalidateClassDescriptionCache"),
    ("NSClassDescription", "inverseForRelationshipKey:"),
    ("NSClassDescription", "register:for:"),
    ("NSClassDescription", "toManyRelationshipKeys"),
    ("NSClassDescription", "toOneRelationshipKeys"),
    ("NSCloneCommand", "keySpecifier"),
    ("NSCloneCommand", "setReceiversSpecifier:"),
    ("NSCloseCommand", "saveOptions"),
    ("NSCoder", "allowedClasses"),
    ("NSCoder", "cgAffineTransformFor:"),
    ("NSCoder", "cgPointFor:"),
    ("NSCoder", "cgRectFor:"),
    ("NSCoder", "cgSizeFor:"),
    ("NSCoder", "cgVectorFor:"),
    ("NSCoder", "decodeArrayOfObjCType:count:at:"),
    ("NSCoder", "decodeArrayOfObjectsOfClass:forKey:"),
    ("NSCoder", "decodeArrayOfObjectsOfClasses:forKey:"),
    ("NSCoder", "decodeBytesForKey:minimumLength:"),
    ("NSCoder", "decodeBytesWithMinimumLength:"),
    ("NSCoder", "decodeBytesWithReturnedLength:"),
    ("NSCoder", "decodeCGAffineTransformForKey:"),
    ("NSCoder", "decodeCGPointForKey:"),
    ("NSCoder", "decodeCGRectForKey:"),
    ("NSCoder", "decodeCGSizeForKey:"),
    ("NSCoder", "decodeCGVectorForKey:"),
    ("NSCoder", "decodeCIntForKey:"),
    ("NSCoder", "decodeData"),
    ("NSCoder", "decodeDataObject"),
    ("NSCoder", "decodeDictionaryWithKeyClass:objectClass:forKey:"),
    ("NSCoder", "decodeDictionaryWithKeysOfClass:objectsOfClass:forKey:"),
    ("NSCoder", "decodeDictionaryWithKeysOfClasses:objectsOfClasses:forKey:"),
    ("NSCoder", "decodeDirectionalEdgeInsetsForKey:"),
    ("NSCoder", "decodeNXColor"),
    ("NSCoder", "decodeNXObject"),
    ("NSCoder", "decodeObjectOf:forKey:"),
    ("NSCoder", "decodePoint"),
    ("NSCoder", "decodePointForKey:"),
    ("NSCoder", "decodePropertyList"),
    ("NSCoder", "decodePropertyListForKey:"),
    ("NSCoder", "decodeRect"),
    ("NSCoder", "decodeRectForKey:"),
    ("NSCoder", "decodeSize"),
    ("NSCoder", "decodeSizeForKey:"),
    ("NSCoder", "decodeTimeForKey:"),
    ("NSCoder", "decodeTimeMappingForKey:"),
    ("NSCoder", "decodeTimeRangeForKey:"),
    ("NSCoder", "decodeTopLevelObject"),
    ("NSCoder", "decodeTopLevelObjectAndReturnError:"),
    ("NSCoder", "decodeTopLevelObjectForKey:"),
    ("NSCoder", "decodeTopLevelObjectForKey:error:"),
    ("NSCoder", "decodeTopLevelObjectOf:forKey:"),
    ("NSCoder", "decodeTopLevelObjectOfClass:forKey:error:"),
    ("NSCoder", "decodeTopLevelObjectOfClasses:forKey:error:"),
    ("NSCoder", "decodeUIEdgeInsetsForKey:"),
    ("NSCoder", "decodeUIOffsetForKey:"),
    ("NSCoder", "decodeValueOfObjCType:at:size:"),
    ("NSCoder", "decodeValuesOfObjCTypes:"),
    ("NSCoder", "decodingFailurePolicy"),
    ("NSCoder", "encode:"),
    ("NSCoder", "encode:forKey:"),
    ("NSCoder", "encodeArrayOfObjCType:count:at:"),
    ("NSCoder", "encodeBycopyObject:"),
    ("NSCoder", "encodeByrefObject:"),
    ("NSCoder", "encodeBytes:length:"),
    ("NSCoder", "encodeCInt:forKey:"),
    ("NSCoder", "encodeConditionalObject:"),
    ("NSCoder", "encodeNXObject:"),
    ("NSCoder", "encodePropertyList:"),
    ("NSCoder", "encodeRootObject:"),
    ("NSCoder", "encodeValuesOfObjCTypes:"),
    ("NSCoder", "error"),
    ("NSCoder", "failWithError:"),
    ("NSCoder", "nsDirectionalEdgeInsetsFor:"),
    ("NSCoder", "stringFor:"),
    ("NSCoder", "systemVersion"),
    ("NSCoder", "uiEdgeInsetsFor:"),
    ("NSCoder", "uiOffsetFor:"),
    ("NSCoder", "versionForClassName:"),
    ("NSCoding", "encodeWith:"),
    ("NSCoding", "encodeWithCoder:"),
    ("NSCoding", "initWithCoder:"),
    ("NSCollectionChangeType", "initWithRawValue:"),
    ("NSCollectionChangeType", "insert"),
    ("NSCollectionChangeType", "remove"),
    ("NSComparisonPredicate", "predicateWithLeftExpression:rightExpression:customSelector:"),
    ("NSComparisonPredicate", "predicateWithLeftExpression:rightExpression:modifier:type:options:"),
    ("NSCompoundPredicate", "initWithAndPredicateWithSubpredicates:"),
    ("NSCompoundPredicate", "initWithNotPredicateWithSubpredicate:"),
    ("NSCompoundPredicate", "initWithOrPredicateWithSubpredicates:"),
    ("NSCondition", "waitUntil:"),
    ("NSConditionLock", "lockBefore:"),
    ("NSConditionLock", "lockWhenCondition:before:"),
    ("NSConditionLock", "try"),
    ("NSConnection", "addRequestMode:"),
    ("NSConnection", "addRunLoop:"),
    ("NSConnection", "allConnections"),
    ("NSConnection", "authCheck"),
    ("NSConnection", "authGen"),
    ("NSConnection", "busy"),
    ("NSConnection", "classInfoImported"),
    ("NSConnection", "connectionWithReceivePort:sendPort:"),
    ("NSConnection", "connectionWithRegisteredName:host:"),
    ("NSConnection", "connectionWithRegisteredName:host:usingNameServer:"),
    ("NSConnection", "currentConversation"),
    ("NSConnection", "defaultConnection"),
    ("NSConnection", "delayedRL"),
    ("NSConnection", "dispatchWithComponents:"),
    ("NSConnection", "doRequest"),
    ("NSConnection", "enableMultipleThreads"),
    ("NSConnection", "independentConversationQueueing"),
    ("NSConnection", "initWithReceivePort:sendPort:"),
    ("NSConnection", "invalidate"),
    ("NSConnection", "invalidateRP"),
    ("NSConnection", "isDead"),
    ("NSConnection", "isMulti"),
    ("NSConnection", "isQueueing"),
    ("NSConnection", "isValid"),
    ("NSConnection", "localObjects"),
    ("NSConnection", "localProxyCount"),
    ("NSConnection", "multipleThreadsEnabled"),
    ("NSConnection", "registerInfo"),
    ("NSConnection", "registerName:"),
    ("NSConnection", "registerName:withNameServer:"),
    ("NSConnection", "releasedProxies"),
    ("NSConnection", "remoteObjects"),
    ("NSConnection", "removeRequestMode:"),
    ("NSConnection", "removeRunLoop:"),
    ("NSConnection", "replMode"),
    ("NSConnection", "replyTimeout"),
    ("NSConnection", "requestTimeout"),
    ("NSConnection", "reserved"),
    ("NSConnection", "rootProxy"),
    ("NSConnection", "rootProxyForConnectionWithRegisteredName:host:"),
    ("NSConnection", "rootProxyForConnectionWithRegisteredName:host:usingNameServer:"),
    ("NSConnection", "runInNewThread"),
    ("NSConnection", "runLoops"),
    ("NSConnection", "serviceConnectionWithName:rootObject:"),
    ("NSConnection", "serviceConnectionWithName:rootObject:usingNameServer:"),
    ("NSConnection", "valid"),
    ("NSConnection", "waitCount"),
    ("NSConnection", "wantsInvalid"),
    ("NSConnectionDelegate", "authenticateComponents:withData:"),
    ("NSConnectionDelegate", "authenticationDataForComponents:"),
    ("NSConnectionDelegate", "connection:handleRequest:"),
    ("NSConnectionDelegate", "connection:shouldMakeNewConnection:"),
    ("NSConnectionDelegate", "createConversationForConnection:"),
    ("NSConnectionDelegate", "makeNewConnection:sender:"),
    ("NSCopying", "copyWith:"),
    ("NSCountedSet", "add:"),
    ("NSCountedSet", "countFor:"),
    ("NSCountedSet", "remove:"),
    ("NSCreateCommand", "createClassDescription"),
    ("NSCreateCommand", "resolvedKeyDictionary"),
    ("NSData", "base64EncodedDataOptions:"),
    ("NSData", "base64EncodedStringOptions:"),
    ("NSData", "base64Encoding"),
    ("NSData", "compressedDataUsingAlgorithm:error:"),
    ("NSData", "compressedUsing:"),
    ("NSData", "decompressedDataUsingAlgorithm:error:"),
    ("NSData", "decompressedUsing:"),
    ("NSData", "enumerateBytes:"),
    ("NSData", "getBytes:"),
    ("NSData", "initWithBase64Encoded:options:"),
    ("NSData", "initWithBase64Encoding:"),
    ("NSData", "initWithBytesNoCopy:length:deallocator:"),
    ("NSData", "initWithContentsOf:"),
    ("NSData", "initWithContentsOf:options:"),
    ("NSData", "initWithContentsOfFile:options:"),
    ("NSData", "isEqualTo:"),
    ("NSData", "rangeOf:options:in:"),
    ("NSData", "subdataWith:"),
    ("NSData", "writeTo:atomically:"),
    ("NSData", "writeTo:options:"),
    ("NSData", "writeToFile:options:"),
    ("NSDataDetector", "checkingTypes"),
    ("NSDataDetector", "dataDetectorWithTypes:error:"),
    ("NSDataDetector", "initWithTypes:"),
    ("NSDataDetector", "initWithTypes:error:"),
    ("NSDate", "addTimeInterval:"),
    ("NSDate", "addingTimeInterval:"),
    ("NSDate", "customPlaygroundQuickLook"),
    ("NSDate", "dateWith:"),
    ("NSDate", "dateWithCalendarFormat:timeZone:"),
    ("NSDate", "dateWithNaturalLanguageString:"),
    ("NSDate", "dateWithNaturalLanguageString:locale:"),
    ("NSDate", "descriptionWith:"),
    ("NSDate", "descriptionWithCalendarFormat:timeZone:locale:"),
    ("NSDate", "initWithSRAbsoluteTime:"),
    ("NSDate", "initWithString:"),
    ("NSDate", "initWithTimeInterval:since:"),
    ("NSDate", "isEqualTo:"),
    ("NSDate", "now"),
    ("NSDate", "srAbsoluteTime"),
    ("NSDate", "timeIntervalSince:"),
    ("NSDateComponents", "dayOfYear"),
    ("NSDateComponents", "isRepeatedDay"),
    ("NSDateComponents", "isValidDateIn:"),
    ("NSDateComponents", "leapMonth"),
    ("NSDateComponents", "setWeek:"),
    ("NSDateComponents", "validDate"),
    ("NSDateComponents", "week"),
    ("NSDateComponentsFormatter", "includesApproximationPhrase"),
    ("NSDateComponentsFormatter", "includesTimeRemainingPhrase"),
    ("NSDateComponentsFormatter", "localizedStringFromDateComponents:unitsStyle:"),
    ("NSDateComponentsFormatter", "referenceDate"),
    ("NSDateComponentsFormatter", "setIncludesApproximationPhrase:"),
    ("NSDateComponentsFormatter", "setIncludesTimeRemainingPhrase:"),
    ("NSDateComponentsFormatter", "setReferenceDate:"),
    ("NSDateFormatter", "allowsNaturalLanguage"),
    ("NSDateFormatter", "defaultFormatterBehavior"),
    ("NSDateFormatter", "formatterBehavior"),
    ("NSDateFormatter", "formattingContext"),
    ("NSDateFormatter", "generatesCalendarDates"),
    ("NSDateFormatter", "initWithDateFormat:allowNaturalLanguage:"),
    ("NSDateFormatter", "lenient"),
    ("NSDateFormatter", "setDefaultFormatterBehavior:"),
    ("NSDateFormatter", "setFormatterBehavior:"),
    ("NSDateFormatter", "setFormattingContext:"),
    ("NSDateFormatter", "setGeneratesCalendarDates:"),
    ("NSDateInterval", "contains:"),
    ("NSDateInterval", "initWithStart:duration:"),
    ("NSDateInterval", "initWithStart:end:"),
    ("NSDateInterval", "intersectionWith:"),
    ("NSDateInterval", "intersects:"),
    ("NSDateInterval", "isEqualTo:"),
    ("NSDecimalNumber", "adding:"),
    ("NSDecimalNumber", "adding:withBehavior:"),
    ("NSDecimalNumber", "bankers"),
    ("NSDecimalNumber", "dividingBy:"),
    ("NSDecimalNumber", "dividingBy:withBehavior:"),
    ("NSDecimalNumber", "down"),
    ("NSDecimalNumber", "maximum"),
    ("NSDecimalNumber", "minimum"),
    ("NSDecimalNumber", "multiplyingBy:"),
    ("NSDecimalNumber", "multiplyingBy:withBehavior:"),
    ("NSDecimalNumber", "multiplyingByPowerOf10:"),
    ("NSDecimalNumber", "multiplyingByPowerOf10:withBehavior:"),
    ("NSDecimalNumber", "plain"),
    ("NSDecimalNumber", "raisingToPower:"),
    ("NSDecimalNumber", "raisingToPower:withBehavior:"),
    ("NSDecimalNumber", "roundingAccordingToBehavior:"),
    ("NSDecimalNumber", "subtracting:"),
    ("NSDecimalNumber", "subtracting:withBehavior:"),
    ("NSDecimalNumber", "up"),
    ("NSDecimalNumberBehaviors", "exceptionDuringOperation:error:leftOperand:rightOperand:"),
    ("NSDecimalNumberBehaviors", "roundingMode"),
    ("NSDecimalNumberBehaviors", "scale"),
    ("NSDecimalNumberHandler", "default"),
    ("NSDeleteCommand", "keySpecifier"),
    ("NSDeleteCommand", "setReceiversSpecifier:"),
    ("NSDictionary", "allKeysFor:"),
    ("NSDictionary", "enumerateKeysAndObjects:"),
    ("NSDictionary", "enumerateKeysAndObjectsOptions:using:"),
    ("NSDictionary", "fileCreationDate"),
    ("NSDictionary", "fileExtensionHidden"),
    ("NSDictionary", "fileGroupOwnerAccountID"),
    ("NSDictionary", "fileGroupOwnerAccountName"),
    ("NSDictionary", "fileHFSCreatorCode"),
    ("NSDictionary", "fileHFSTypeCode"),
    ("NSDictionary", "fileIsAppendOnly"),
    ("NSDictionary", "fileIsImmutable"),
    ("NSDictionary", "fileModificationDate"),
    ("NSDictionary", "fileOwnerAccountID"),
    ("NSDictionary", "fileOwnerAccountName"),
    ("NSDictionary", "filePosixPermissions"),
    ("NSDictionary", "fileSize"),
    ("NSDictionary", "fileSystemFileNumber"),
    ("NSDictionary", "fileSystemNumber"),
    ("NSDictionary", "fileType"),
    ("NSDictionary", "initWithContentsOf:"),
    ("NSDictionary", "initWithContentsOf:error:"),
    ("NSDictionary", "initWithContentsOfURL:error:"),
    ("NSDictionary", "initWithDictionaryLiteral:"),
    ("NSDictionary", "initWithObject:forKey:"),
    ("NSDictionary", "isEqualTo:"),
    ("NSDictionary", "keysOfEntriesOptions:passingTest:"),
    ("NSDictionary", "keysSortedByValueComparator:"),
    ("NSDictionary", "keysSortedByValueOptions:usingComparator:"),
    ("NSDictionary", "keysSortedByValueUsing:"),
    ("NSDictionary", "makeIterator"),
    ("NSDictionary", "subscript:"),
    ("NSDictionary", "writeTo:"),
    ("NSDictionary", "writeTo:atomically:"),
    ("NSDirectoryEnumerator", "isEnumeratingDirectoryPostOrder"),
    ("NSDiscardableContent", "beginContentAccess"),
    ("NSDiscardableContent", "discardContentIfPossible"),
    ("NSDiscardableContent", "endContentAccess"),
    ("NSDiscardableContent", "isContentDiscarded"),
    ("NSDistantObject", "connectionForProxy"),
    ("NSDistantObject", "initWithCoder:"),
    ("NSDistantObject", "initWithLocal:connection:"),
    ("NSDistantObject", "initWithTarget:connection:"),
    ("NSDistantObject", "proxyWithLocal:connection:"),
    ("NSDistantObject", "proxyWithTarget:connection:"),
    ("NSDistantObject", "setProtocolForProxy:"),
    ("NSDistantObjectRequest", "connection"),
    ("NSDistantObjectRequest", "conversation"),
    ("NSDistantObjectRequest", "invocation"),
    ("NSDistantObjectRequest", "replyWithException:"),
    ("NSDistributedLock", "break"),
    ("NSDistributedLock", "initWithPath:"),
    ("NSDistributedLock", "lockDate"),
    ("NSDistributedLock", "lockWithPath:"),
    ("NSDistributedLock", "try"),
    ("NSDistributedLock", "unlock"),
    ("NSEdgeInsets", "bottom"),
    ("NSEdgeInsets", "initWithTop:left:bottom:right:"),
    ("NSEdgeInsets", "left"),
    ("NSEdgeInsets", "right"),
    ("NSEdgeInsets", "top"),
    ("NSEnergyFormatter", "forFoodEnergyUse"),
    ("NSEnergyFormatter", "unitStringFromJoules:usedUnit:"),
    ("NSEnumerationOptions", "concurrent"),
    ("NSEnumerationOptions", "initWithRawValue:"),
    ("NSEnumerationOptions", "reverse"),
    ("NSError", "fileProviderErrorForCollisionWith:"),
    ("NSError", "fileProviderErrorForNonExistentItemWithIdentifier:"),
    ("NSError", "fileProviderErrorForRejectedDeletionOf:"),
    ("NSError", "setUserInfoValueProviderForDomain:provider:"),
    ("NSError", "underlyingErrors"),
    ("NSError", "userInfoValueProviderForDomain:"),
    ("NSException", "raise:format:arguments:"),
    ("NSException", "reserved"),
    ("NSExceptionName", "abortModalException"),
    ("NSExceptionName", "abortPrintingException"),
    ("NSExceptionName", "accessibilityException"),
    ("NSExceptionName", "appKitIgnoredException"),
    ("NSExceptionName", "appKitVirtualMemoryException"),
    ("NSExceptionName", "badBitmapParametersException"),
    ("NSExceptionName", "badComparisonException"),
    ("NSExceptionName", "badRTFColorTableException"),
    ("NSExceptionName", "badRTFDirectiveException"),
    ("NSExceptionName", "badRTFFontTableException"),
    ("NSExceptionName", "badRTFStyleSheetException"),
    ("NSExceptionName", "browserIllegalDelegateException"),
    ("NSExceptionName", "characterConversionException"),
    ("NSExceptionName", "colorListIOException"),
    ("NSExceptionName", "colorListNotEditableException"),
    ("NSExceptionName", "decimalNumberDivideByZeroException"),
    ("NSExceptionName", "decimalNumberExactnessException"),
    ("NSExceptionName", "decimalNumberOverflowException"),
    ("NSExceptionName", "decimalNumberUnderflowException"),
    ("NSExceptionName", "destinationInvalidException"),
    ("NSExceptionName", "draggingException"),
    ("NSExceptionName", "fileHandleOperationException"),
    ("NSExceptionName", "fontUnavailableException"),
    ("NSExceptionName", "genericException"),
    ("NSExceptionName", "illegalSelectorException"),
    ("NSExceptionName", "imageCacheException"),
    ("NSExceptionName", "inconsistentArchiveException"),
    ("NSExceptionName", "initWithRawValue:"),
    ("NSExceptionName", "internalInconsistencyException"),
    ("NSExceptionName", "invalidArchiveOperationException"),
    ("NSExceptionName", "invalidArgumentException"),
    ("NSExceptionName", "invalidReceivePortException"),
    ("NSExceptionName", "invalidSendPortException"),
    ("NSExceptionName", "invalidUnarchiveOperationException"),
    ("NSExceptionName", "invocationOperationCancelledException"),
    ("NSExceptionName", "invocationOperationVoidResultException"),
    ("NSExceptionName", "mallocException"),
    ("NSExceptionName", "nibLoadingException"),
    ("NSExceptionName", "objectInaccessibleException"),
    ("NSExceptionName", "objectNotAvailableException"),
    ("NSExceptionName", "oldStyleException"),
    ("NSExceptionName", "parseErrorException"),
    ("NSExceptionName", "pasteboardCommunicationException"),
    ("NSExceptionName", "portReceiveException"),
    ("NSExceptionName", "portSendException"),
    ("NSExceptionName", "portTimeoutException"),
    ("NSExceptionName", "printOperationExistsException"),
    ("NSExceptionName", "printPackageException"),
    ("NSExceptionName", "printingCommunicationException"),
    ("NSExceptionName", "rangeException"),
    ("NSExceptionName", "textLineTooLongException"),
    ("NSExceptionName", "textNoSelectionException"),
    ("NSExceptionName", "textReadException"),
    ("NSExceptionName", "textWriteException"),
    ("NSExceptionName", "typedStreamVersionException"),
    ("NSExceptionName", "undefinedKeyException"),
    ("NSExceptionName", "windowServerCommunicationException"),
    ("NSExceptionName", "wordTablesReadException"),
    ("NSExceptionName", "wordTablesWriteException"),
    ("NSExpression", "aggregate"),
    ("NSExpression", "allowEvaluation"),
    ("NSExpression", "expressionBlock"),
    ("NSExpression", "expressionValueWith:context:"),
    ("NSExpression", "expressionWithFormat:"),
    ("NSExpression", "expressionWithFormat:argumentArray:"),
    ("NSExpression", "expressionWithFormat:arguments:"),
    ("NSExpression", "false"),
    ("NSExpression", "id"),
    ("NSExpression", "initWithBlock:arguments:"),
    ("NSExpression", "initWithExpressionType:"),
    ("NSExpression", "initWithForAggregate:"),
    ("NSExpression", "initWithForBlock:arguments:"),
    ("NSExpression", "initWithForConditional:trueExpression:falseExpression:"),
    ("NSExpression", "initWithForConstantValue:"),
    ("NSExpression", "initWithForFunction:arguments:"),
    ("NSExpression", "initWithForFunction:selectorName:arguments:"),
    ("NSExpression", "initWithForIntersectSet:with:"),
    ("NSExpression", "initWithForKeyPath:"),
    ("NSExpression", "initWithForMinusSet:with:"),
    ("NSExpression", "initWithForSubquery:usingIteratorVariable:predicate:"),
    ("NSExpression", "initWithForUnionSet:with:"),
    ("NSExpression", "initWithForVariable:"),
    ("NSExpression", "initWithFormat::"),
    ("NSExpression", "initWithFormat:argumentArray:"),
    ("NSExpression", "initWithFormat:arguments:"),
    ("NSExpression", "intersectSet"),
    ("NSExpression", "left"),
    ("NSExpression", "minusSet"),
    ("NSExpression", "reserved"),
    ("NSExpression", "right"),
    ("NSExpression", "subquery"),
    ("NSExpression", "true"),
    ("NSExpression", "unionSet"),
    ("NSExtensionContext", "cancelRequestWithError:"),
    ("NSExtensionContext", "completeRequestReturningItems:completionHandler:"),
    ("NSExtensionContext", "completeRequestWithBroadcast:broadcastConfiguration:setupInfo:"),
    ("NSExtensionContext", "completeRequestWithBroadcast:setupInfo:"),
    ("NSExtensionContext", "dismissNotificationContentExtension"),
    ("NSExtensionContext", "hostedViewMaximumAllowedSize"),
    ("NSExtensionContext", "hostedViewMinimumAllowedSize"),
    ("NSExtensionContext", "inputItems"),
    ("NSExtensionContext", "intent"),
    ("NSExtensionContext", "interfaceParametersDescription"),
    ("NSExtensionContext", "loadBroadcastingApplicationInfoCompletion:"),
    ("NSExtensionContext", "mediaPlayingPaused"),
    ("NSExtensionContext", "mediaPlayingStarted"),
    ("NSExtensionContext", "notificationActions"),
    ("NSExtensionContext", "open:completionHandler:"),
    ("NSExtensionContext", "openURL:completionHandler:"),
    ("NSExtensionContext", "performNotificationDefaultAction"),
    ("NSExtensionContext", "widgetActiveDisplayMode"),
    ("NSExtensionContext", "widgetLargestAvailableDisplayMode"),
    ("NSExtensionContext", "widgetMaximumSizeFor:"),
    ("NSExtensionItem", "attachments"),
    ("NSExtensionItem", "attributedContentText"),
    ("NSExtensionItem", "attributedTitle"),
    ("NSExtensionItem", "setAttachments:"),
    ("NSExtensionItem", "setAttributedContentText:"),
    ("NSExtensionItem", "setAttributedTitle:"),
    ("NSExtensionItem", "setUserInfo:"),
    ("NSExtensionItem", "userInfo"),
    ("NSExtensionRequestHandling", "beginRequestWith:"),
    ("NSExtensionRequestHandling", "beginRequestWithExtensionContext:"),
    ("NSFastEnumeration", "countByEnumeratingWith:objects:count:"),
    ("NSFastEnumeration", "countByEnumeratingWithState:objects:count:"),
    ("NSFastEnumerationState", "extra"),
    ("NSFastEnumerationState", "initWithState:itemsPtr:mutationsPtr:extra:"),
    ("NSFastEnumerationState", "itemsPtr"),
    ("NSFastEnumerationState", "mutationsPtr"),
    ("NSFastEnumerationState", "state"),
    ("NSFileAccessIntent", "readingIntentWith:options:"),
    ("NSFileAccessIntent", "readingIntentWithURL:options:"),
    ("NSFileAccessIntent", "url"),
    ("NSFileAccessIntent", "writingIntentWith:options:"),
    ("NSFileCoordinator", "addFilePresenter:"),
    ("NSFileCoordinator", "cancel"),
    ("NSFileCoordinator", "coordinateAccessWithIntents:queue:byAccessor:"),
    ("NSFileCoordinator", "coordinateReadingItemAt:options:error:byAccessor:"),
    ("NSFileCoordinator", "coordinateReadingItemAt:options:writingItemAt:options:error:byAccessor:"),
    ("NSFileCoordinator", "coordinateReadingItemAtURL:options:error:byAccessor:"),
    ("NSFileCoordinator", "coordinateReadingItemAtURL:options:writingItemAtURL:options:error:byAccessor:"),
    ("NSFileCoordinator", "coordinateWith:queue:byAccessor:"),
    ("NSFileCoordinator", "coordinateWritingItemAt:options:error:byAccessor:"),
    ("NSFileCoordinator", "coordinateWritingItemAt:options:writingItemAt:options:error:byAccessor:"),
    ("NSFileCoordinator", "coordinateWritingItemAtURL:options:error:byAccessor:"),
    ("NSFileCoordinator", "coordinateWritingItemAtURL:options:writingItemAtURL:options:error:byAccessor:"),
    ("NSFileCoordinator", "filePresenters"),
    ("NSFileCoordinator", "initWithFilePresenter:"),
    ("NSFileCoordinator", "itemAt:didChangeUbiquityAttributes:"),
    ("NSFileCoordinator", "itemAt:didMoveTo:"),
    ("NSFileCoordinator", "itemAt:willMoveTo:"),
    ("NSFileCoordinator", "itemAtURL:didChangeUbiquityAttributes:"),
    ("NSFileCoordinator", "itemAtURL:didMoveToURL:"),
    ("NSFileCoordinator", "itemAtURL:willMoveToURL:"),
    ("NSFileCoordinator", "prepareForReadingItemsAt:options:writingItemsAt:options:error:byAccessor:"),
    ("NSFileCoordinator", "prepareForReadingItemsAtURLs:options:writingItemsAtURLs:options:error:byAccessor:"),
    ("NSFileCoordinator", "purposeIdentifier"),
    ("NSFileCoordinator", "removeFilePresenter:"),
    ("NSFileCoordinator", "setPurposeIdentifier:"),
    ("NSFileHandle", "acceptConnectionInBackgroundAndNotify"),
    ("NSFileHandle", "acceptConnectionInBackgroundAndNotifyForModes:"),
    ("NSFileHandle", "closeAndReturnError:"),
    ("NSFileHandle", "getOffset:error:"),
    ("NSFileHandle", "readDataToEndOfFileAndReturnError:"),
    ("NSFileHandle", "readDataUpToLength:error:"),
    ("NSFileHandle", "readInBackgroundAndNotifyForModes:"),
    ("NSFileHandle", "readToEndOfFileInBackgroundAndNotifyForModes:"),
    ("NSFileHandle", "seekToEndReturningOffset:error:"),
    ("NSFileHandle", "seekToOffset:error:"),
    ("NSFileHandle", "setVoid:"),
    ("NSFileHandle", "synchronizeAndReturnError:"),
    ("NSFileHandle", "truncateAtOffset:error:"),
    ("NSFileHandle", "void"),
    ("NSFileHandle", "waitForDataInBackgroundAndNotify"),
    ("NSFileHandle", "waitForDataInBackgroundAndNotifyForModes:"),
    ("NSFileHandle", "writeData:error:"),
    ("NSFileManager", "URLForPublishingUbiquitousItemAtURL:expirationDate:error:"),
    ("NSFileManager", "URLForUbiquityContainerIdentifier:"),
    ("NSFileManager", "changeFileAttributes:atPath:"),
    ("NSFileManager", "componentsToDisplayForPath:"),
    ("NSFileManager", "contentsEqualAtPath:andPath:"),
    ("NSFileManager", "copyPath:toPath:handler:"),
    ("NSFileManager", "createDirectoryAtPath:attributes:"),
    ("NSFileManager", "createSymbolicLinkAtPath:pathContent:"),
    ("NSFileManager", "createSymbolicLinkAtURL:withDestinationURL:error:"),
    ("NSFileManager", "directoryContentsAtPath:"),
    ("NSFileManager", "displayNameAtPath:"),
    ("NSFileManager", "evictUbiquitousItemAtURL:error:"),
    ("NSFileManager", "fileAttributesAtPath:traverseLink:"),
    ("NSFileManager", "fileSystemAttributesAtPath:"),
    ("NSFileManager", "fileSystemRepresentationWithPath:"),
    ("NSFileManager", "getFileProviderServicesForItemAtURL:completionHandler:"),
    ("NSFileManager", "getRelationship:ofDirectory:inDomain:toItemAtURL:error:"),
    ("NSFileManager", "getRelationship:ofDirectoryAtURL:toItemAtURL:error:"),
    ("NSFileManager", "homeDirectoryForUser:"),
    ("NSFileManager", "isUbiquitousItemAtURL:"),
    ("NSFileManager", "linkItemAtURL:toURL:error:"),
    ("NSFileManager", "linkPath:toPath:handler:"),
    ("NSFileManager", "mountedVolumeURLsIncludingResourceValuesForKeys:options:"),
    ("NSFileManager", "movePath:toPath:handler:"),
    ("NSFileManager", "pathContentOfSymbolicLinkAtPath:"),
    ("NSFileManager", "removeFileAtPath:handler:"),
    ("NSFileManager", "setUbiquitous:itemAtURL:destinationURL:error:"),
    ("NSFileManager", "startDownloadingUbiquitousItemAtURL:error:"),
    ("NSFileManager", "stringWithFileSystemRepresentation:length:"),
    ("NSFileManager", "ubiquityIdentityToken"),
    ("NSFileManager", "unmountVolumeAtURL:options:completionHandler:"),
    ("NSFileManagerDelegate", "fileManager:shouldCopyItemAtPath:toPath:"),
    ("NSFileManagerDelegate", "fileManager:shouldCopyItemAtURL:toURL:"),
    ("NSFileManagerDelegate", "fileManager:shouldLinkItemAtPath:toPath:"),
    ("NSFileManagerDelegate", "fileManager:shouldLinkItemAtURL:toURL:"),
    ("NSFileManagerDelegate", "fileManager:shouldMoveItemAtPath:toPath:"),
    ("NSFileManagerDelegate", "fileManager:shouldMoveItemAtURL:toURL:"),
    ("NSFileManagerDelegate", "fileManager:shouldProceedAfterError:copyingItemAtPath:toPath:"),
    ("NSFileManagerDelegate", "fileManager:shouldProceedAfterError:copyingItemAtURL:toURL:"),
    ("NSFileManagerDelegate", "fileManager:shouldProceedAfterError:linkingItemAtPath:toPath:"),
    ("NSFileManagerDelegate", "fileManager:shouldProceedAfterError:linkingItemAtURL:toURL:"),
    ("NSFileManagerDelegate", "fileManager:shouldProceedAfterError:movingItemAtPath:toPath:"),
    ("NSFileManagerDelegate", "fileManager:shouldProceedAfterError:movingItemAtURL:toURL:"),
    ("NSFileManagerDelegate", "fileManager:shouldProceedAfterError:removingItemAtPath:"),
    ("NSFileManagerDelegate", "fileManager:shouldProceedAfterError:removingItemAtURL:"),
    ("NSFileManagerDelegate", "fileManager:shouldRemoveItemAtPath:"),
    ("NSFileManagerDelegate", "fileManager:shouldRemoveItemAtURL:"),
    ("NSFileManagerResumeSyncBehavior", "afterUploadWithFailOnConflict"),
    ("NSFileManagerResumeSyncBehavior", "dropLocalChanges"),
    ("NSFileManagerResumeSyncBehavior", "initWithRawValue:"),
    ("NSFileManagerResumeSyncBehavior", "preserveLocalChanges"),
    ("NSFileManagerSupportedSyncControls", "failUploadOnConflict"),
    ("NSFileManagerSupportedSyncControls", "initWithRawValue:"),
    ("NSFileManagerSupportedSyncControls", "pauseSync"),
    ("NSFileManagerUploadLocalVersionConflictPolicy", "conflictPolicyDefault"),
    ("NSFileManagerUploadLocalVersionConflictPolicy", "conflictPolicyFailOnConflict"),
    ("NSFileManagerUploadLocalVersionConflictPolicy", "initWithRawValue:"),
    ("NSFilePresenter", "accommodatePresentedItemDeletionCompletionHandler:"),
    ("NSFilePresenter", "accommodatePresentedItemDeletionWithCompletionHandler:"),
    ("NSFilePresenter", "accommodatePresentedItemEvictionCompletionHandler:"),
    ("NSFilePresenter", "accommodatePresentedSubitemDeletionAt:completionHandler:"),
    ("NSFilePresenter", "accommodatePresentedSubitemDeletionAtURL:completionHandler:"),
    ("NSFilePresenter", "observedPresentedItemUbiquityAttributes"),
    ("NSFilePresenter", "presentedItemDidChange"),
    ("NSFilePresenter", "presentedItemDidChangeUbiquityAttributes:"),
    ("NSFilePresenter", "presentedItemDidGain:"),
    ("NSFilePresenter", "presentedItemDidGainVersion:"),
    ("NSFilePresenter", "presentedItemDidLose:"),
    ("NSFilePresenter", "presentedItemDidLoseVersion:"),
    ("NSFilePresenter", "presentedItemDidMoveTo:"),
    ("NSFilePresenter", "presentedItemDidMoveToURL:"),
    ("NSFilePresenter", "presentedItemDidResolveConflict:"),
    ("NSFilePresenter", "presentedItemDidResolveConflictVersion:"),
    ("NSFilePresenter", "presentedItemOperationQueue"),
    ("NSFilePresenter", "presentedItemURL"),
    ("NSFilePresenter", "presentedSubitemAt:didGain:"),
    ("NSFilePresenter", "presentedSubitemAt:didLose:"),
    ("NSFilePresenter", "presentedSubitemAt:didMoveTo:"),
    ("NSFilePresenter", "presentedSubitemAt:didResolve:"),
    ("NSFilePresenter", "presentedSubitemAtURL:didGainVersion:"),
    ("NSFilePresenter", "presentedSubitemAtURL:didLoseVersion:"),
    ("NSFilePresenter", "presentedSubitemAtURL:didMoveToURL:"),
    ("NSFilePresenter", "presentedSubitemAtURL:didResolveConflictVersion:"),
    ("NSFilePresenter", "presentedSubitemDidAppearAt:"),
    ("NSFilePresenter", "presentedSubitemDidAppearAtURL:"),
    ("NSFilePresenter", "presentedSubitemDidChangeAt:"),
    ("NSFilePresenter", "presentedSubitemDidChangeAtURL:"),
    ("NSFilePresenter", "primaryPresentedItemURL"),
    ("NSFilePresenter", "relinquishPresentedItemToReader:"),
    ("NSFilePresenter", "relinquishPresentedItemToWriter:"),
    ("NSFilePresenter", "savePresentedItemChangesCompletionHandler:"),
    ("NSFilePresenter", "savePresentedItemChangesWithCompletionHandler:"),
    ("NSFileProviderService", "getFileProviderConnectionCompletionHandler:"),
    ("NSFileProviderService", "getFileProviderConnectionWithCompletionHandler:"),
    ("NSFileProviderService", "name"),
    ("NSFileProviderServiceName", "initWithRawValue:"),
    ("NSFileVersion", "addOfItemAt:withContentsOf:options:"),
    ("NSFileVersion", "addVersionOfItemAtURL:withContentsOfURL:options:error:"),
    ("NSFileVersion", "conflict"),
    ("NSFileVersion", "currentVersionOfItemAt:"),
    ("NSFileVersion", "discardable"),
    ("NSFileVersion", "getNonlocalVersionsOfItemAt:completionHandler:"),
    ("NSFileVersion", "hasLocalContents"),
    ("NSFileVersion", "hasThumbnail"),
    ("NSFileVersion", "initWithOfItemAtURL:forPersistentIdentifier:"),
    ("NSFileVersion", "originatorNameComponents"),
    ("NSFileVersion", "otherVersionsOfItemAt:"),
    ("NSFileVersion", "remove"),
    ("NSFileVersion", "removeOtherVersionsOfItemAt:"),
    ("NSFileVersion", "replaceItemAt:options:"),
    ("NSFileVersion", "resolved"),
    ("NSFileVersion", "temporaryDirectoryURLForNewVersionOfItemAt:"),
    ("NSFileVersion", "temporaryDirectoryURLForNewVersionOfItemAtURL:"),
    ("NSFileVersion", "unresolvedConflictVersionsOfItemAt:"),
    ("NSFileVersion", "url"),
    ("NSFileVersion", "versionItemAt:forPersistentIdentifier:"),
    ("NSFileWrapper", "addFileWithPath:"),
    ("NSFileWrapper", "addFileWrapper:"),
    ("NSFileWrapper", "addRegularFileWithContents:preferredFilename:"),
    ("NSFileWrapper", "addSymbolicLinkWithDestination:preferredFilename:"),
    ("NSFileWrapper", "directory"),
    ("NSFileWrapper", "fileAttributes"),
    ("NSFileWrapper", "fileWrappers"),
    ("NSFileWrapper", "filename"),
    ("NSFileWrapper", "initDirectoryWithFileWrappers:"),
    ("NSFileWrapper", "initRegularFileWithContents:"),
    ("NSFileWrapper", "initSymbolicLinkWithDestination:"),
    ("NSFileWrapper", "initSymbolicLinkWithDestinationURL:"),
    ("NSFileWrapper", "initWithPath:"),
    ("NSFileWrapper", "initWithSerializedRepresentation:"),
    ("NSFileWrapper", "initWithURL:options:error:"),
    ("NSFileWrapper", "keyForFileWrapper:"),
    ("NSFileWrapper", "matchesContentsOfURL:"),
    ("NSFileWrapper", "needsToBeUpdatedFromPath:"),
    ("NSFileWrapper", "preferredFilename"),
    ("NSFileWrapper", "readFromURL:options:error:"),
    ("NSFileWrapper", "regularFile"),
    ("NSFileWrapper", "regularFileContents"),
    ("NSFileWrapper", "removeFileWrapper:"),
    ("NSFileWrapper", "serializedRepresentation"),
    ("NSFileWrapper", "setFileAttributes:"),
    ("NSFileWrapper", "setFilename:"),
    ("NSFileWrapper", "setPreferredFilename:"),
    ("NSFileWrapper", "symbolicLink"),
    ("NSFileWrapper", "symbolicLinkDestination"),
    ("NSFileWrapper", "symbolicLinkDestinationURL"),
    ("NSFileWrapper", "updateFromPath:"),
    ("NSFileWrapper", "writeToFile:atomically:updateFilenames:"),
    ("NSFileWrapper", "writeToURL:options:originalContentsURL:error:"),
    ("NSFormatter", "isPartialStringValid:proposedSelectedRange:originalString:originalSelectedRange:errorDescription:"),
    ("NSGarbageCollector", "collectExhaustively"),
    ("NSGarbageCollector", "collectIfNeeded"),
    ("NSGarbageCollector", "defaultCollector"),
    ("NSGarbageCollector", "disable"),
    ("NSGarbageCollector", "disableCollectorForPointer:"),
    ("NSGarbageCollector", "enable"),
    ("NSGarbageCollector", "enableCollectorForPointer:"),
    ("NSGarbageCollector", "isCollecting"),
    ("NSGarbageCollector", "isEnabled"),
    ("NSGrammaticalCase", "ablative"),
    ("NSGrammaticalCase", "accusative"),
    ("NSGrammaticalCase", "adessive"),
    ("NSGrammaticalCase", "allative"),
    ("NSGrammaticalCase", "dative"),
    ("NSGrammaticalCase", "elative"),
    ("NSGrammaticalCase", "essive"),
    ("NSGrammaticalCase", "genitive"),
    ("NSGrammaticalCase", "illative"),
    ("NSGrammaticalCase", "inessive"),
    ("NSGrammaticalCase", "initWithRawValue:"),
    ("NSGrammaticalCase", "instrumental"),
    ("NSGrammaticalCase", "locative"),
    ("NSGrammaticalCase", "nominative"),
    ("NSGrammaticalCase", "notSet"),
    ("NSGrammaticalCase", "prepositional"),
    ("NSGrammaticalCase", "translative"),
    ("NSGrammaticalDefiniteness", "definite"),
    ("NSGrammaticalDefiniteness", "indefinite"),
    ("NSGrammaticalDefiniteness", "initWithRawValue:"),
    ("NSGrammaticalDefiniteness", "notSet"),
    ("NSGrammaticalDetermination", "dependent"),
    ("NSGrammaticalDetermination", "independent"),
    ("NSGrammaticalDetermination", "initWithRawValue:"),
    ("NSGrammaticalDetermination", "notSet"),
    ("NSGrammaticalGender", "feminine"),
    ("NSGrammaticalGender", "initWithRawValue:"),
    ("NSGrammaticalGender", "masculine"),
    ("NSGrammaticalGender", "neuter"),
    ("NSGrammaticalGender", "notSet"),
    ("NSGrammaticalNumber", "initWithRawValue:"),
    ("NSGrammaticalNumber", "notSet"),
    ("NSGrammaticalNumber", "plural"),
    ("NSGrammaticalNumber", "pluralFew"),
    ("NSGrammaticalNumber", "pluralMany"),
    ("NSGrammaticalNumber", "pluralTwo"),
    ("NSGrammaticalNumber", "singular"),
    ("NSGrammaticalNumber", "zero"),
    ("NSGrammaticalPartOfSpeech", "abbreviation"),
    ("NSGrammaticalPartOfSpeech", "adjective"),
    ("NSGrammaticalPartOfSpeech", "adposition"),
    ("NSGrammaticalPartOfSpeech", "adverb"),
    ("NSGrammaticalPartOfSpeech", "conjunction"),
    ("NSGrammaticalPartOfSpeech", "determiner"),
    ("NSGrammaticalPartOfSpeech", "initWithRawValue:"),
    ("NSGrammaticalPartOfSpeech", "interjection"),
    ("NSGrammaticalPartOfSpeech", "letter"),
    ("NSGrammaticalPartOfSpeech", "notSet"),
    ("NSGrammaticalPartOfSpeech", "noun"),
    ("NSGrammaticalPartOfSpeech", "numeral"),
    ("NSGrammaticalPartOfSpeech", "particle"),
    ("NSGrammaticalPartOfSpeech", "preposition"),
    ("NSGrammaticalPartOfSpeech", "pronoun"),
    ("NSGrammaticalPartOfSpeech", "verb"),
    ("NSGrammaticalPerson", "first"),
    ("NSGrammaticalPerson", "initWithRawValue:"),
    ("NSGrammaticalPerson", "notSet"),
    ("NSGrammaticalPerson", "second"),
    ("NSGrammaticalPerson", "third"),
    ("NSGrammaticalPronounType", "initWithRawValue:"),
    ("NSGrammaticalPronounType", "notSet"),
    ("NSGrammaticalPronounType", "personal"),
    ("NSGrammaticalPronounType", "possessive"),
    ("NSGrammaticalPronounType", "reflexive"),
    ("NSHTTPCookie", "HTTPOnly"),
    ("NSHTTPCookie", "sameSitePolicy"),
    ("NSHTTPCookie", "secure"),
    ("NSHTTPCookie", "sessionOnly"),
    ("NSHTTPCookieStorage", "getCookiesForTask:completionHandler:"),
    ("NSHTTPCookieStorage", "sharedCookieStorageForGroupContainerIdentifier:"),
    ("NSHTTPCookieStorage", "storeCookies:forTask:"),
    ("NSHTTPURLResponse", "valueForHTTPHeaderField:"),
    ("NSHashTable", "add:"),
    ("NSHashTable", "anyObject"),
    ("NSHashTable", "contains:"),
    ("NSHashTable", "hashTableWithWeakObjects"),
    ("NSHashTable", "initWithOptions:"),
    ("NSHashTable", "initWithPointerFunctions:capacity:"),
    ("NSHashTable", "intersect:"),
    ("NSHashTable", "intersects:"),
    ("NSHashTable", "isEqualTo:"),
    ("NSHashTable", "isSubsetOf:"),
    ("NSHashTable", "minus:"),
    ("NSHashTable", "pointerFunctions"),
    ("NSHashTable", "remove:"),
    ("NSHashTable", "union:"),
    ("NSHashTable", "weakObjects"),
    ("NSHashTableCallBacks", "describe"),
    ("NSHashTableCallBacks", "initWithHash:isEqual:retain:release:describe:"),
    ("NSHashTableCallBacks", "isEqual"),
    ("NSISO8601DateFormatter", "stringFromDate:timeZone:formatOptions:"),
    ("NSIndexPath", "adding:"),
    ("NSIndexPath", "getIndexes:"),
    ("NSIndexPath", "initWithForItem:inSection:"),
    ("NSIndexPath", "initWithForRow:inSection:"),
    ("NSIndexPath", "removingLastIndex"),
    ("NSIndexSet", "contains:"),
    ("NSIndexSet", "containsIn:"),
    ("NSIndexSet", "countOfIndexesIn:"),
    ("NSIndexSet", "enumerate:"),
    ("NSIndexSet", "enumerateIn:options:using:"),
    ("NSIndexSet", "enumerateOptions:using:"),
    ("NSIndexSet", "enumerateRanges:"),
    ("NSIndexSet", "enumerateRangesIn:options:using:"),
    ("NSIndexSet", "enumerateRangesInRange:options:usingBlock:"),
    ("NSIndexSet", "enumerateRangesOptions:using:"),
    ("NSIndexSet", "indexGreaterThanOrEqualTo:"),
    ("NSIndexSet", "indexIn:options:passingTest:"),
    ("NSIndexSet", "indexLessThanOrEqualTo:"),
    ("NSIndexSet", "indexOptions:passingTest:"),
    ("NSIndexSet", "indexesIn:options:passingTest:"),
    ("NSIndexSet", "indexesOptions:passingTest:"),
    ("NSIndexSet", "initWithIndexesIn:"),
    ("NSIndexSet", "intersectsIn:"),
    ("NSIndexSet", "isEqualTo:"),
    ("NSIndexSet", "makeIterator"),
    ("NSIndexSpecifier", "index"),
    ("NSIndexSpecifier", "initWithCoder:"),
    ("NSIndexSpecifier", "initWithContainerClassDescription:containerSpecifier:key:index:"),
    ("NSInflectionRule", "automaticRule"),
    ("NSInflectionRule", "canInflectLanguage:"),
    ("NSInflectionRule", "canInflectPreferredLocalization"),
    ("NSInflectionRuleExplicit", "initWithMorphology:"),
    ("NSInflectionRuleExplicit", "morphology"),
    ("NSInvocation", "invokeUsingIMP:"),
    ("NSInvocationOperation", "initWithInvocation:"),
    ("NSInvocationOperation", "initWithTarget:selector:object:"),
    ("NSInvocationOperation", "invocation"),
    ("NSInvocationOperation", "result"),
    ("NSItemProvider", "containerFrame"),
    ("NSItemProvider", "errorDomain"),
    ("NSItemProvider", "hasRepresentationConformingToTypeIdentifier:fileOptions:"),
    ("NSItemProvider", "initWithContentsOf:"),
    ("NSItemProvider", "initWithContentsOf:contentType:openInPlace:coordinated:visibility:"),
    ("NSItemProvider", "initWithContentsOfURL:"),
    ("NSItemProvider", "initWithContentsOfURL:contentType:openInPlace:coordinated:visibility:"),
    ("NSItemProvider", "loadDataRepresentationFor:completionHandler:"),
    ("NSItemProvider", "loadDataRepresentationForContentType:completionHandler:"),
    ("NSItemProvider", "loadDataRepresentationForTypeIdentifier:completionHandler:"),
    ("NSItemProvider", "loadFileRepresentationFor:openInPlace:completionHandler:"),
    ("NSItemProvider", "loadFileRepresentationForContentType:openInPlace:completionHandler:"),
    ("NSItemProvider", "loadFileRepresentationForTypeIdentifier:completionHandler:"),
    ("NSItemProvider", "loadInPlaceFileRepresentationForTypeIdentifier:completionHandler:"),
    ("NSItemProvider", "loadPreviewImageOptions:completionHandler:"),
    ("NSItemProvider", "loadPreviewImageWithOptions:completionHandler:"),
    ("NSItemProvider", "loadTransferableType:completionHandler:"),
    ("NSItemProvider", "preferredPresentationSize"),
    ("NSItemProvider", "preferredPresentationStyle"),
    ("NSItemProvider", "previewImageHandler"),
    ("NSItemProvider", "register:"),
    ("NSItemProvider", "registerCKShare:container:allowedSharingOptions:"),
    ("NSItemProvider", "registerCKShareContainer:allowedSharingOptions:preparationHandler:"),
    ("NSItemProvider", "registerCKShareWithContainer:allowedSharingOptions:preparationHandler:"),
    ("NSItemProvider", "registerCloudKitShare:container:"),
    ("NSItemProvider", "registerCloudKitSharePreparationHandler:"),
    ("NSItemProvider", "registerDataRepresentationFor:visibility:loadHandler:"),
    ("NSItemProvider", "registerDataRepresentationForContentType:visibility:loadHandler:"),
    ("NSItemProvider", "registerDataRepresentationForTypeIdentifier:visibility:loadHandler:"),
    ("NSItemProvider", "registerFileRepresentationFor:visibility:openInPlace:loadHandler:"),
    ("NSItemProvider", "registerFileRepresentationForContentType:visibility:openInPlace:loadHandler:"),
    ("NSItemProvider", "registerFileRepresentationForTypeIdentifier:fileOptions:visibility:loadHandler:"),
    ("NSItemProvider", "registerGroupActivity:"),
    ("NSItemProvider", "registerGroupActivityPreparationHandler:"),
    ("NSItemProvider", "registerObjectOfClass:visibility:loadHandler:"),
    ("NSItemProvider", "registeredContentTypes"),
    ("NSItemProvider", "registeredContentTypesConformingTo:"),
    ("NSItemProvider", "registeredContentTypesForOpenInPlace"),
    ("NSItemProvider", "registeredTypeIdentifiersFileOptions:"),
    ("NSItemProvider", "setPreviewImageHandler:"),
    ("NSItemProvider", "sourceFrame"),
    ("NSItemProvider", "teamData"),
    ("NSItemProviderFileOptions", "initWithRawValue:"),
    ("NSItemProviderFileOptions", "openInPlace"),
    ("NSItemProviderReading", "objectWithItemProviderData:typeIdentifier:"),
    ("NSItemProviderReading", "objectWithItemProviderData:typeIdentifier:error:"),
    ("NSItemProviderReading", "readableTypeIdentifiersForItemProvider"),
    ("NSItemProviderRepresentationVisibility", "all"),
    ("NSItemProviderRepresentationVisibility", "group"),
    ("NSItemProviderRepresentationVisibility", "initWithRawValue:"),
    ("NSItemProviderRepresentationVisibility", "ownProcess"),
    ("NSItemProviderRepresentationVisibility", "team"),
    ("NSItemProviderWriting", "itemProviderVisibilityForRepresentationWithTypeIdentifier:"),
    ("NSItemProviderWriting", "loadDataWithTypeIdentifier:forItemProviderCompletionHandler:"),
    ("NSItemProviderWriting", "writableTypeIdentifiersForItemProvider"),
    ("NSKeyValueChange", "initWithRawValue:"),
    ("NSKeyValueChange", "insertion"),
    ("NSKeyValueChange", "removal"),
    ("NSKeyValueChange", "replacement"),
    ("NSKeyValueChange", "setting"),
    ("NSKeyValueChangeKey", "indexesKey"),
    ("NSKeyValueChangeKey", "initWithRawValue:"),
    ("NSKeyValueChangeKey", "kindKey"),
    ("NSKeyValueChangeKey", "newKey"),
    ("NSKeyValueChangeKey", "notificationIsPriorKey"),
    ("NSKeyValueChangeKey", "oldKey"),
    ("NSKeyValueObservingOptions", "initWithRawValue:"),
    ("NSKeyValueObservingOptions", "initial"),
    ("NSKeyValueObservingOptions", "old"),
    ("NSKeyValueObservingOptions", "prior"),
    ("NSKeyValueOperator", "averageKeyValueOperator"),
    ("NSKeyValueOperator", "countKeyValueOperator"),
    ("NSKeyValueOperator", "distinctUnionOfArraysKeyValueOperator"),
    ("NSKeyValueOperator", "distinctUnionOfObjectsKeyValueOperator"),
    ("NSKeyValueOperator", "distinctUnionOfSetsKeyValueOperator"),
    ("NSKeyValueOperator", "initWithRawValue:"),
    ("NSKeyValueOperator", "maximumKeyValueOperator"),
    ("NSKeyValueOperator", "minimumKeyValueOperator"),
    ("NSKeyValueOperator", "sumKeyValueOperator"),
    ("NSKeyValueOperator", "unionOfArraysKeyValueOperator"),
    ("NSKeyValueOperator", "unionOfObjectsKeyValueOperator"),
    ("NSKeyValueOperator", "unionOfSetsKeyValueOperator"),
    ("NSKeyValueSetMutationKind", "initWithRawValue:"),
    ("NSKeyValueSetMutationKind", "intersect"),
    ("NSKeyValueSetMutationKind", "minus"),
    ("NSKeyValueSetMutationKind", "set"),
    ("NSKeyValueSetMutationKind", "union"),
    ("NSKeyValueSharedObservers", "addSharedObserver:forKey:options:context:"),
    ("NSKeyValueSharedObservers", "initWithObservableClass:"),
    ("NSKeyValueSharedObservers", "snapshot"),
    ("NSKeyedArchiver", "archivedDataWithRootObject:requiringSecureCoding:"),
    ("NSKeyedArchiver", "classNameFor:"),
    ("NSKeyedArchiver", "encode:forKey:"),
    ("NSKeyedArchiver", "encodeEncodable:forKey:"),
    ("NSKeyedArchiver", "initWithForWritingWith:"),
    ("NSKeyedArchiver", "initWithForWritingWithMutableData:"),
    ("NSKeyedArchiver", "initWithRequiringSecureCoding:"),
    ("NSKeyedArchiver", "setClassName:for:"),
    ("NSKeyedArchiverDelegate", "archiver:didEncode:"),
    ("NSKeyedArchiverDelegate", "archiver:didEncodeObject:"),
    ("NSKeyedArchiverDelegate", "archiver:willEncode:"),
    ("NSKeyedArchiverDelegate", "archiver:willEncodeObject:"),
    ("NSKeyedArchiverDelegate", "archiver:willReplace:with:"),
    ("NSKeyedArchiverDelegate", "archiver:willReplaceObject:withObject:"),
    ("NSKeyedArchiverDelegate", "archiverDidFinish:"),
    ("NSKeyedArchiverDelegate", "archiverWillFinish:"),
    ("NSKeyedUnarchiver", "decodeDecodable:forKey:"),
    ("NSKeyedUnarchiver", "decodeTopLevelDecodable:forKey:"),
    ("NSKeyedUnarchiver", "initWithForReadingFrom:"),
    ("NSKeyedUnarchiver", "initWithForReadingFromData:"),
    ("NSKeyedUnarchiver", "initWithForReadingWith:"),
    ("NSKeyedUnarchiver", "initWithForReadingWithData:"),
    ("NSKeyedUnarchiver", "unarchiveObjectWith:"),
    ("NSKeyedUnarchiver", "unarchiveTopLevelObjectWithData:"),
    ("NSKeyedUnarchiver", "unarchiveTopLevelObjectWithData:error:"),
    ("NSKeyedUnarchiver", "unarchivedArrayOfObjectsOfClass:from:"),
    ("NSKeyedUnarchiver", "unarchivedArrayOfObjectsOfClass:fromData:error:"),
    ("NSKeyedUnarchiver", "unarchivedArrayOfObjectsOfClasses:from:"),
    ("NSKeyedUnarchiver", "unarchivedArrayOfObjectsOfClasses:fromData:error:"),
    ("NSKeyedUnarchiver", "unarchivedDictionaryKeysOfClasses:objectsOfClasses:from:"),
    ("NSKeyedUnarchiver", "unarchivedDictionaryOfKeyClass:objectClass:from:"),
    ("NSKeyedUnarchiver", "unarchivedDictionaryWithKeysOfClass:objectsOfClass:fromData:error:"),
    ("NSKeyedUnarchiver", "unarchivedDictionaryWithKeysOfClasses:objectsOfClasses:fromData:error:"),
    ("NSKeyedUnarchiver", "unarchivedObjectOfClass:from:"),
    ("NSKeyedUnarchiver", "unarchivedObjectOfClasses:from:"),
    ("NSKeyedUnarchiverDelegate", "unarchiver:cannotDecodeObjectOfClassName:originalClasses:"),
    ("NSKeyedUnarchiverDelegate", "unarchiver:didDecode:"),
    ("NSKeyedUnarchiverDelegate", "unarchiver:didDecodeObject:"),
    ("NSKeyedUnarchiverDelegate", "unarchiver:willReplace:with:"),
    ("NSKeyedUnarchiverDelegate", "unarchiver:willReplaceObject:withObject:"),
    ("NSKeyedUnarchiverDelegate", "unarchiverDidFinish:"),
    ("NSKeyedUnarchiverDelegate", "unarchiverWillFinish:"),
    ("NSLengthFormatter", "forPersonHeightUse"),
    ("NSLengthFormatter", "unitStringFromMeters:usedUnit:"),
    ("NSLinguisticTag", "adjective"),
    ("NSLinguisticTag", "adverb"),
    ("NSLinguisticTag", "classifier"),
    ("NSLinguisticTag", "closeParenthesis"),
    ("NSLinguisticTag", "closeQuote"),
    ("NSLinguisticTag", "conjunction"),
    ("NSLinguisticTag", "dash"),
    ("NSLinguisticTag", "determiner"),
    ("NSLinguisticTag", "idiom"),
    ("NSLinguisticTag", "initWithRawValue:"),
    ("NSLinguisticTag", "interjection"),
    ("NSLinguisticTag", "noun"),
    ("NSLinguisticTag", "number"),
    ("NSLinguisticTag", "openParenthesis"),
    ("NSLinguisticTag", "openQuote"),
    ("NSLinguisticTag", "organizationName"),
    ("NSLinguisticTag", "other"),
    ("NSLinguisticTag", "otherPunctuation"),
    ("NSLinguisticTag", "otherWhitespace"),
    ("NSLinguisticTag", "otherWord"),
    ("NSLinguisticTag", "paragraphBreak"),
    ("NSLinguisticTag", "particle"),
    ("NSLinguisticTag", "personalName"),
    ("NSLinguisticTag", "placeName"),
    ("NSLinguisticTag", "preposition"),
    ("NSLinguisticTag", "pronoun"),
    ("NSLinguisticTag", "punctuation"),
    ("NSLinguisticTag", "sentenceTerminator"),
    ("NSLinguisticTag", "verb"),
    ("NSLinguisticTag", "whitespace"),
    ("NSLinguisticTag", "word"),
    ("NSLinguisticTag", "wordJoiner"),
    ("NSLinguisticTagScheme", "initWithRawValue:"),
    ("NSLinguisticTagScheme", "language"),
    ("NSLinguisticTagScheme", "lemma"),
    ("NSLinguisticTagScheme", "lexicalClass"),
    ("NSLinguisticTagScheme", "nameType"),
    ("NSLinguisticTagScheme", "nameTypeOrLexicalClass"),
    ("NSLinguisticTagScheme", "script"),
    ("NSLinguisticTagScheme", "tokenType"),
    ("NSLinguisticTagger", "availableTagSchemesFor:language:"),
    ("NSLinguisticTagger", "availableTagSchemesForUnit:language:"),
    ("NSLinguisticTagger", "dominantLanguage"),
    ("NSLinguisticTagger", "dominantLanguageFor:"),
    ("NSLinguisticTagger", "dominantLanguageForString:"),
    ("NSLinguisticTagger", "enumerateTagsFor:range:unit:scheme:options:orthography:using:"),
    ("NSLinguisticTagger", "enumerateTagsForString:range:unit:scheme:options:orthography:usingBlock:"),
    ("NSLinguisticTagger", "enumerateTagsIn:scheme:options:using:"),
    ("NSLinguisticTagger", "enumerateTagsIn:unit:scheme:options:using:"),
    ("NSLinguisticTagger", "enumerateTagsInRange:unit:scheme:options:usingBlock:"),
    ("NSLinguisticTagger", "orthographyAt:effectiveRange:"),
    ("NSLinguisticTagger", "orthographyAtIndex:effectiveRange:"),
    ("NSLinguisticTagger", "possibleTagsAt:scheme:tokenRange:sentenceRange:scores:"),
    ("NSLinguisticTagger", "possibleTagsAtIndex:scheme:tokenRange:sentenceRange:scores:"),
    ("NSLinguisticTagger", "sentenceRangeFor:"),
    ("NSLinguisticTagger", "sentenceRangeForRange:"),
    ("NSLinguisticTagger", "stringEditedIn:changeInLength:"),
    ("NSLinguisticTagger", "stringEditedInRange:changeInLength:"),
    ("NSLinguisticTagger", "tagAt:scheme:tokenRange:sentenceRange:"),
    ("NSLinguisticTagger", "tagAt:unit:scheme:tokenRange:"),
    ("NSLinguisticTagger", "tagAtIndex:scheme:tokenRange:sentenceRange:"),
    ("NSLinguisticTagger", "tagAtIndex:unit:scheme:tokenRange:"),
    ("NSLinguisticTagger", "tagFor:at:unit:scheme:orthography:tokenRange:"),
    ("NSLinguisticTagger", "tagForString:atIndex:unit:scheme:orthography:tokenRange:"),
    ("NSLinguisticTagger", "tagsFor:range:unit:scheme:options:orthography:tokenRanges:"),
    ("NSLinguisticTagger", "tagsForString:range:unit:scheme:options:orthography:tokenRanges:"),
    ("NSLinguisticTagger", "tagsIn:scheme:options:tokenRanges:"),
    ("NSLinguisticTagger", "tagsIn:unit:scheme:options:tokenRanges:"),
    ("NSLinguisticTagger", "tagsInRange:unit:scheme:options:tokenRanges:"),
    ("NSLinguisticTagger", "tokenRangeAt:unit:"),
    ("NSLinguisticTagger", "tokenRangeAtIndex:unit:"),
    ("NSLinguisticTaggerUnit", "document"),
    ("NSLinguisticTaggerUnit", "initWithRawValue:"),
    ("NSLinguisticTaggerUnit", "paragraph"),
    ("NSLinguisticTaggerUnit", "sentence"),
    ("NSLinguisticTaggerUnit", "word"),
    ("NSListFormatter", "itemFormatter"),
    ("NSListFormatter", "setItemFormatter:"),
    ("NSLocale", "alternateQuotationBeginDelimiter"),
    ("NSLocale", "alternateQuotationEndDelimiter"),
    ("NSLocale", "autoupdatingCurrent"),
    ("NSLocale", "canonicalLanguageIdentifierFrom:"),
    ("NSLocale", "canonicalLocaleIdentifierFrom:"),
    ("NSLocale", "collationIdentifier"),
    ("NSLocale", "current"),
    ("NSLocale", "currentLocaleDidChangeNotification"),
    ("NSLocale", "exemplarCharacterSet"),
    ("NSLocale", "isoCountryCodes"),
    ("NSLocale", "isoCurrencyCodes"),
    ("NSLocale", "isoLanguageCodes"),
    ("NSLocale", "languageIdentifier"),
    ("NSLocale", "localeIdentifierFromWindowsLocaleCode:"),
    ("NSLocale", "localizedStringForCollationIdentifier:"),
    ("NSLocale", "quotationBeginDelimiter"),
    ("NSLocale", "quotationEndDelimiter"),
    ("NSLocale", "regionCode"),
    ("NSLocale", "system"),
    ("NSLocale", "windowsLocaleCodeFromLocaleIdentifier:"),
    ("NSLocalizedNumberFormatRule", "automatic"),
    ("NSLock", "lockBefore:"),
    ("NSLock", "try"),
    ("NSLocking", "lock"),
    ("NSLocking", "unlock"),
    ("NSLocking", "withLock:"),
    ("NSLogicalTest", "initWithAndTestWith:"),
    ("NSLogicalTest", "initWithAndTestWithTests:"),
    ("NSLogicalTest", "initWithNotTestWith:"),
    ("NSLogicalTest", "initWithNotTestWithTest:"),
    ("NSLogicalTest", "initWithOrTestWith:"),
    ("NSLogicalTest", "initWithOrTestWithTests:"),
    ("NSLogicalTest", "isTrue"),
    ("NSMachBootstrapServer", "servicePortWithName:"),
    ("NSMachPort", "initWithMachPort:"),
    ("NSMachPort", "initWithMachPort:options:"),
    ("NSMachPort", "portWithMachPort:"),
    ("NSMachPort", "portWithMachPort:options:"),
    ("NSMachPort", "removeFrom:forMode:"),
    ("NSMachPort", "scheduleIn:forMode:"),
    ("NSMachPortDelegate", "handleMachMessage:"),
    ("NSMapTable", "initWithKeyOptions:valueOptions:"),
    ("NSMapTable", "initWithKeyPointerFunctions:valuePointerFunctions:capacity:"),
    ("NSMapTable", "mapTableWithStrongToStrongObjects"),
    ("NSMapTable", "mapTableWithStrongToWeakObjects"),
    ("NSMapTable", "mapTableWithWeakToStrongObjects"),
    ("NSMapTable", "mapTableWithWeakToWeakObjects"),
    ("NSMapTable", "strongToStrongObjects"),
    ("NSMapTable", "strongToWeakObjects"),
    ("NSMapTable", "weakToStrongObjects"),
    ("NSMapTable", "weakToWeakObjects"),
    ("NSMapTableKeyCallBacks", "describe"),
    ("NSMapTableKeyCallBacks", "initWithHash:isEqual:retain:release:describe:notAKeyMarker:"),
    ("NSMapTableKeyCallBacks", "isEqual"),
    ("NSMapTableKeyCallBacks", "notAKeyMarker"),
    ("NSMapTableValueCallBacks", "describe"),
    ("NSMapTableValueCallBacks", "initWithRetain:release:describe:"),
    ("NSMassFormatter", "forPersonMassUse"),
    ("NSMassFormatter", "unitStringFromKilograms:usedUnit:"),
    ("NSMeasurement", "adding:"),
    ("NSMeasurement", "canBeConvertedTo:"),
    ("NSMeasurement", "convertingTo:"),
    ("NSMeasurement", "initWithDoubleValue:unit:"),
    ("NSMeasurement", "measurementByAddingMeasurement:"),
    ("NSMeasurement", "measurementBySubtractingMeasurement:"),
    ("NSMeasurement", "subtracting:"),
    ("NSMetadataItem", "attributes"),
    ("NSMetadataItem", "initWithURL:"),
    ("NSMetadataItem", "initWithUrl:"),
    ("NSMetadataItem", "valueForAttribute:"),
    ("NSMetadataItem", "valuesForAttributes:"),
    ("NSMetadataQuery", "delegate"),
    ("NSMetadataQuery", "disableUpdates"),
    ("NSMetadataQuery", "enableUpdates"),
    ("NSMetadataQuery", "enumerateResults:"),
    ("NSMetadataQuery", "enumerateResultsOptions:using:"),
    ("NSMetadataQuery", "enumerateResultsUsingBlock:"),
    ("NSMetadataQuery", "enumerateResultsWithOptions:usingBlock:"),
    ("NSMetadataQuery", "gathering"),
    ("NSMetadataQuery", "groupedResults"),
    ("NSMetadataQuery", "groupingAttributes"),
    ("NSMetadataQuery", "indexOfResult:"),
    ("NSMetadataQuery", "isGathering"),
    ("NSMetadataQuery", "isStarted"),
    ("NSMetadataQuery", "isStopped"),
    ("NSMetadataQuery", "notificationBatchingInterval"),
    ("NSMetadataQuery", "operationQueue"),
    ("NSMetadataQuery", "predicate"),
    ("NSMetadataQuery", "resultAt:"),
    ("NSMetadataQuery", "resultAtIndex:"),
    ("NSMetadataQuery", "resultCount"),
    ("NSMetadataQuery", "results"),
    ("NSMetadataQuery", "searchItems"),
    ("NSMetadataQuery", "searchScopes"),
    ("NSMetadataQuery", "setDelegate:"),
    ("NSMetadataQuery", "setGroupingAttributes:"),
    ("NSMetadataQuery", "setNotificationBatchingInterval:"),
    ("NSMetadataQuery", "setOperationQueue:"),
    ("NSMetadataQuery", "setPredicate:"),
    ("NSMetadataQuery", "setSearchItems:"),
    ("NSMetadataQuery", "setSearchScopes:"),
    ("NSMetadataQuery", "setSortDescriptors:"),
    ("NSMetadataQuery", "setValueListAttributes:"),
    ("NSMetadataQuery", "sortDescriptors"),
    ("NSMetadataQuery", "start"),
    ("NSMetadataQuery", "startQuery"),
    ("NSMetadataQuery", "started"),
    ("NSMetadataQuery", "stop"),
    ("NSMetadataQuery", "stopQuery"),
    ("NSMetadataQuery", "stopped"),
    ("NSMetadataQuery", "valueListAttributes"),
    ("NSMetadataQuery", "valueLists"),
    ("NSMetadataQuery", "valueOfAttribute:forResultAt:"),
    ("NSMetadataQuery", "valueOfAttribute:forResultAtIndex:"),
    ("NSMetadataQueryAttributeValueTuple", "attribute"),
    ("NSMetadataQueryAttributeValueTuple", "count"),
    ("NSMetadataQueryAttributeValueTuple", "value"),
    ("NSMetadataQueryDelegate", "metadataQuery:replacementObjectForResultObject:"),
    ("NSMetadataQueryDelegate", "metadataQuery:replacementValueForAttribute:value:"),
    ("NSMetadataQueryResultGroup", "attribute"),
    ("NSMetadataQueryResultGroup", "resultAt:"),
    ("NSMetadataQueryResultGroup", "resultAtIndex:"),
    ("NSMetadataQueryResultGroup", "resultCount"),
    ("NSMetadataQueryResultGroup", "results"),
    ("NSMetadataQueryResultGroup", "subgroups"),
    ("NSMetadataQueryResultGroup", "value"),
    ("NSMiddleSpecifier", "initWithCoder:"),
    ("NSMiddleSpecifier", "initWithContainerClassDescription:containerSpecifier:key:"),
    ("NSMorphology", "customPronounForLanguage:"),
    ("NSMorphology", "definiteness"),
    ("NSMorphology", "determination"),
    ("NSMorphology", "grammaticalCase"),
    ("NSMorphology", "grammaticalGender"),
    ("NSMorphology", "grammaticalPerson"),
    ("NSMorphology", "number"),
    ("NSMorphology", "partOfSpeech"),
    ("NSMorphology", "pronounType"),
    ("NSMorphology", "setCustomPronoun:forLanguage:error:"),
    ("NSMorphology", "setGrammaticalGender:"),
    ("NSMorphology", "setNumber:"),
    ("NSMorphology", "setPartOfSpeech:"),
    ("NSMorphology", "unspecified"),
    ("NSMorphology", "userMorphology"),
    ("NSMorphologyCustomPronoun", "isSupportedForLanguage:"),
    ("NSMorphologyCustomPronoun", "objectForm"),
    ("NSMorphologyCustomPronoun", "possessiveAdjectiveForm"),
    ("NSMorphologyCustomPronoun", "possessiveForm"),
    ("NSMorphologyCustomPronoun", "reflexiveForm"),
    ("NSMorphologyCustomPronoun", "requiredKeysForLanguage:"),
    ("NSMorphologyCustomPronoun", "setObjectForm:"),
    ("NSMorphologyCustomPronoun", "setPossessiveAdjectiveForm:"),
    ("NSMorphologyCustomPronoun", "setPossessiveForm:"),
    ("NSMorphologyCustomPronoun", "setReflexiveForm:"),
    ("NSMorphologyCustomPronoun", "setSubjectForm:"),
    ("NSMorphologyCustomPronoun", "subjectForm"),
    ("NSMorphologyPronoun", "dependentMorphology"),
    ("NSMorphologyPronoun", "initWithPronoun:morphology:dependentMorphology:"),
    ("NSMorphologyPronoun", "morphology"),
    ("NSMorphologyPronoun", "pronoun"),
    ("NSMoveCommand", "keySpecifier"),
    ("NSMoveCommand", "setReceiversSpecifier:"),
    ("NSMutableArray", "add:"),
    ("NSMutableArray", "addObjectsFrom:"),
    ("NSMutableArray", "applyDifference:"),
    ("NSMutableArray", "exchangeObjectAt:withObjectAt:"),
    ("NSMutableArray", "filterUsing:"),
    ("NSMutableArray", "initWithCoder:"),
    ("NSMutableArray", "insert:at:"),
    ("NSMutableArray", "remove:"),
    ("NSMutableArray", "remove:in:"),
    ("NSMutableArray", "removeObjectAt:"),
    ("NSMutableArray", "removeObjectIdenticalTo:in:"),
    ("NSMutableArray", "removeObjectsAt:"),
    ("NSMutableArray", "removeObjectsFromIndices:numIndices:"),
    ("NSMutableArray", "removeObjectsIn:"),
    ("NSMutableArray", "replaceObjectAt:with:"),
    ("NSMutableArray", "replaceObjectsAt:with:"),
    ("NSMutableArray", "replaceObjectsIn:withObjectsFrom:"),
    ("NSMutableArray", "replaceObjectsIn:withObjectsFrom:range:"),
    ("NSMutableArray", "sort:context:"),
    ("NSMutableArray", "sortComparator:"),
    ("NSMutableArray", "sortOptions:usingComparator:"),
    ("NSMutableArray", "sortUsing:"),
    ("NSMutableAttributedString", "append:"),
    ("NSMutableAttributedString", "appendLocalizedFormat:"),
    ("NSMutableAttributedString", "applyFontTraits:range:"),
    ("NSMutableAttributedString", "deleteCharactersIn:"),
    ("NSMutableAttributedString", "fixAttachmentAttributeIn:"),
    ("NSMutableAttributedString", "fixAttributesIn:"),
    ("NSMutableAttributedString", "fixFontAttributeIn:"),
    ("NSMutableAttributedString", "fixParagraphStyleAttributeIn:"),
    ("NSMutableAttributedString", "insert:at:"),
    ("NSMutableAttributedString", "readFrom:options:documentAttributes:"),
    ("NSMutableAttributedString", "readFromFileURL:options:documentAttributes:"),
    ("NSMutableAttributedString", "replaceCharactersIn:with:"),
    ("NSMutableAttributedString", "setAlignment:range:"),
    ("NSMutableAttributedString", "setBaseWritingDirection:range:"),
    ("NSMutableAttributedString", "subscriptRange:"),
    ("NSMutableAttributedString", "superscriptRange:"),
    ("NSMutableAttributedString", "unscriptRange:"),
    ("NSMutableAttributedString", "updateAttachmentsFromPath:"),
    ("NSMutableCharacterSet", "addCharactersIn:"),
    ("NSMutableCharacterSet", "alphanumeric"),
    ("NSMutableCharacterSet", "capitalizedLetter"),
    ("NSMutableCharacterSet", "control"),
    ("NSMutableCharacterSet", "decimalDigit"),
    ("NSMutableCharacterSet", "decomposable"),
    ("NSMutableCharacterSet", "formIntersectionWith:"),
    ("NSMutableCharacterSet", "formUnionWith:"),
    ("NSMutableCharacterSet", "illegal"),
    ("NSMutableCharacterSet", "initWithCharactersIn:"),
    ("NSMutableCharacterSet", "initWithContentsOfFile:"),
    ("NSMutableCharacterSet", "initWithRange:"),
    ("NSMutableCharacterSet", "letter"),
    ("NSMutableCharacterSet", "lowercaseLetter"),
    ("NSMutableCharacterSet", "newline"),
    ("NSMutableCharacterSet", "nonBase"),
    ("NSMutableCharacterSet", "punctuation"),
    ("NSMutableCharacterSet", "removeCharactersIn:"),
    ("NSMutableCharacterSet", "symbol"),
    ("NSMutableCharacterSet", "uppercaseLetter"),
    ("NSMutableCharacterSet", "whitespace"),
    ("NSMutableCharacterSet", "whitespaceAndNewline"),
    ("NSMutableCopying", "mutableCopyWith:"),
    ("NSMutableData", "append:"),
    ("NSMutableData", "append:length:"),
    ("NSMutableData", "compressUsing:"),
    ("NSMutableData", "compressUsingAlgorithm:error:"),
    ("NSMutableData", "decompressUsing:"),
    ("NSMutableData", "decompressUsingAlgorithm:error:"),
    ("NSMutableData", "replaceBytesIn:withBytes:"),
    ("NSMutableData", "replaceBytesIn:withBytes:length:"),
    ("NSMutableData", "resetBytesIn:"),
    ("NSMutableDictionary", "addApplicationParameterHeader:length:"),
    ("NSMutableDictionary", "addAuthorizationChallengeHeader:length:"),
    ("NSMutableDictionary", "addAuthorizationResponseHeader:length:"),
    ("NSMutableDictionary", "addBodyHeader:length:endOfBody:"),
    ("NSMutableDictionary", "addByteSequenceHeader:length:"),
    ("NSMutableDictionary", "addConnectionIDHeader:length:"),
    ("NSMutableDictionary", "addCountHeader:"),
    ("NSMutableDictionary", "addDescriptionHeader:"),
    ("NSMutableDictionary", "addEntriesFrom:"),
    ("NSMutableDictionary", "addHTTPHeader:length:"),
    ("NSMutableDictionary", "addImageDescriptorHeader:length:"),
    ("NSMutableDictionary", "addImageHandleHeader:"),
    ("NSMutableDictionary", "addLengthHeader:"),
    ("NSMutableDictionary", "addNameHeader:"),
    ("NSMutableDictionary", "addObjectClassHeader:length:"),
    ("NSMutableDictionary", "addTargetHeader:length:"),
    ("NSMutableDictionary", "addTime4ByteHeader:"),
    ("NSMutableDictionary", "addTimeISOHeader:length:"),
    ("NSMutableDictionary", "addTypeHeader:"),
    ("NSMutableDictionary", "addUserDefinedHeader:length:"),
    ("NSMutableDictionary", "addWhoHeader:length:"),
    ("NSMutableDictionary", "dictionaryWithSharedKeySet:"),
    ("NSMutableDictionary", "getHeaderBytes"),
    ("NSMutableDictionary", "initWithOBEXHeadersData:"),
    ("NSMutableDictionary", "initWithOBEXHeadersData:headersDataSize:"),
    ("NSMutableDictionary", "withOBEXHeadersData:headersDataSize:"),
    ("NSMutableIndexSet", "add:"),
    ("NSMutableIndexSet", "addIn:"),
    ("NSMutableIndexSet", "remove:"),
    ("NSMutableIndexSet", "removeIn:"),
    ("NSMutableIndexSet", "shiftIndexesStartingAt:by:"),
    ("NSMutableOrderedSet", "add:"),
    ("NSMutableOrderedSet", "add:count:"),
    ("NSMutableOrderedSet", "addObjectsFrom:"),
    ("NSMutableOrderedSet", "applyDifference:"),
    ("NSMutableOrderedSet", "exchangeObjectAt:withObjectAt:"),
    ("NSMutableOrderedSet", "filterUsing:"),
    ("NSMutableOrderedSet", "insert:at:"),
    ("NSMutableOrderedSet", "intersect:"),
    ("NSMutableOrderedSet", "minus:"),
    ("NSMutableOrderedSet", "moveObjectsAt:to:"),
    ("NSMutableOrderedSet", "remove:"),
    ("NSMutableOrderedSet", "removeObjectAt:"),
    ("NSMutableOrderedSet", "removeObjectsAt:"),
    ("NSMutableOrderedSet", "removeObjectsIn:"),
    ("NSMutableOrderedSet", "replaceObjectAt:with:"),
    ("NSMutableOrderedSet", "replaceObjectsAt:with:"),
    ("NSMutableOrderedSet", "replaceObjectsIn:with:count:"),
    ("NSMutableOrderedSet", "setObject:at:"),
    ("NSMutableOrderedSet", "sortComparator:"),
    ("NSMutableOrderedSet", "sortOptions:usingComparator:"),
    ("NSMutableOrderedSet", "sortUsing:"),
    ("NSMutableOrderedSet", "union:"),
    ("NSMutableSet", "add:"),
    ("NSMutableSet", "addObjectsFrom:"),
    ("NSMutableSet", "filterUsing:"),
    ("NSMutableSet", "intersect:"),
    ("NSMutableSet", "minus:"),
    ("NSMutableSet", "remove:"),
    ("NSMutableSet", "union:"),
    ("NSMutableString", "append:"),
    ("NSMutableString", "appendFormat::"),
    ("NSMutableString", "deleteCharactersIn:"),
    ("NSMutableString", "insert:at:"),
    ("NSMutableString", "replaceCharactersIn:with:"),
    ("NSMutableString", "replaceOccurrencesOf:with:options:range:"),
    ("NSMutableURLRequest", "allowsPersistentDNS"),
    ("NSMutableURLRequest", "allowsUltraConstrainedNetworkAccess"),
    ("NSMutableURLRequest", "bindTo:"),
    ("NSMutableURLRequest", "cookiePartitionIdentifier"),
    ("NSMutableURLRequest", "httpBody"),
    ("NSMutableURLRequest", "httpBodyStream"),
    ("NSMutableURLRequest", "httpMethod"),
    ("NSMutableURLRequest", "httpShouldHandleCookies"),
    ("NSMutableURLRequest", "httpShouldUsePipelining"),
    ("NSMutableURLRequest", "requiresDNSSECValidation"),
    ("NSMutableURLRequest", "setRequiresDNSSECValidation:"),
    ("NSMutableURLRequest", "url"),
    ("NSNameSpecifier", "initWithCoder:"),
    ("NSNameSpecifier", "initWithContainerClassDescription:containerSpecifier:key:name:"),
    ("NSNameSpecifier", "name"),
    ("NSNetServiceBrowser", "delegate"),
    ("NSNetServiceBrowser", "includesPeerToPeer"),
    ("NSNetServiceBrowser", "removeFromRunLoop:forMode:"),
    ("NSNetServiceBrowser", "scheduleInRunLoop:forMode:"),
    ("NSNetServiceBrowser", "searchForBrowsableDomains"),
    ("NSNetServiceBrowser", "searchForRegistrationDomains"),
    ("NSNetServiceBrowser", "searchForServicesOfType:inDomain:"),
    ("NSNetServiceBrowser", "setDelegate:"),
    ("NSNetServiceBrowser", "setIncludesPeerToPeer:"),
    ("NSNetServiceBrowser", "stop"),
    ("NSNetServiceBrowserDelegate", "netServiceBrowser:didFindDomain:moreComing:"),
    ("NSNetServiceBrowserDelegate", "netServiceBrowser:didFindService:moreComing:"),
    ("NSNetServiceBrowserDelegate", "netServiceBrowser:didNotSearch:"),
    ("NSNetServiceBrowserDelegate", "netServiceBrowser:didRemoveDomain:moreComing:"),
    ("NSNetServiceBrowserDelegate", "netServiceBrowser:didRemoveService:moreComing:"),
    ("NSNetServiceBrowserDelegate", "netServiceBrowserDidStopSearch:"),
    ("NSNetServiceBrowserDelegate", "netServiceBrowserWillSearch:"),
    ("NSNetServiceDelegate", "netService:didAcceptConnectionWithInputStream:outputStream:"),
    ("NSNetServiceDelegate", "netService:didNotPublish:"),
    ("NSNetServiceDelegate", "netService:didNotResolve:"),
    ("NSNetServiceDelegate", "netService:didUpdateTXTRecordData:"),
    ("NSNetServiceDelegate", "netServiceDidPublish:"),
    ("NSNetServiceDelegate", "netServiceDidResolveAddress:"),
    ("NSNetServiceDelegate", "netServiceDidStop:"),
    ("NSNetServiceDelegate", "netServiceWillPublish:"),
    ("NSNetServiceDelegate", "netServiceWillResolve:"),
    ("NSNotification", "initWithName:object:"),
    ("NSNotificationQueue", "defaultQueue"),
    ("NSNotificationQueue", "dequeueNotificationsMatching:coalesceMask:"),
    ("NSNotificationQueue", "enqueueNotification:postingStyle:"),
    ("NSNotificationQueue", "enqueueNotification:postingStyle:coalesceMask:forModes:"),
    ("NSNotificationQueue", "initWithNotificationCenter:"),
    ("NSNumber", "initWithValue:"),
    ("NSNumber", "int16Value"),
    ("NSNumber", "int32Value"),
    ("NSNumber", "int64Value"),
    ("NSNumber", "int8Value"),
    ("NSNumber", "isEqualTo:"),
    ("NSNumber", "uint16Value"),
    ("NSNumber", "uint32Value"),
    ("NSNumber", "uint64Value"),
    ("NSNumber", "uint8Value"),
    ("NSNumber", "uintValue"),
    ("NSNumberFormatter", "attributedStringForNil"),
    ("NSNumberFormatter", "attributedStringForNotANumber"),
    ("NSNumberFormatter", "attributedStringForZero"),
    ("NSNumberFormatter", "defaultFormatterBehavior"),
    ("NSNumberFormatter", "format"),
    ("NSNumberFormatter", "formatterBehavior"),
    ("NSNumberFormatter", "formattingContext"),
    ("NSNumberFormatter", "hasThousandSeparators"),
    ("NSNumberFormatter", "lenient"),
    ("NSNumberFormatter", "localizesFormat"),
    ("NSNumberFormatter", "roundingBehavior"),
    ("NSNumberFormatter", "setAttributedStringForNil:"),
    ("NSNumberFormatter", "setAttributedStringForNotANumber:"),
    ("NSNumberFormatter", "setAttributedStringForZero:"),
    ("NSNumberFormatter", "setDefaultFormatterBehavior:"),
    ("NSNumberFormatter", "setFormat:"),
    ("NSNumberFormatter", "setFormatterBehavior:"),
    ("NSNumberFormatter", "setFormattingContext:"),
    ("NSNumberFormatter", "setHasThousandSeparators:"),
    ("NSNumberFormatter", "setLocalizesFormat:"),
    ("NSNumberFormatter", "setRoundingBehavior:"),
    ("NSNumberFormatter", "setTextAttributesForNegativeInfinity:"),
    ("NSNumberFormatter", "setTextAttributesForNegativeValues:"),
    ("NSNumberFormatter", "setTextAttributesForNil:"),
    ("NSNumberFormatter", "setTextAttributesForNotANumber:"),
    ("NSNumberFormatter", "setTextAttributesForPositiveInfinity:"),
    ("NSNumberFormatter", "setTextAttributesForPositiveValues:"),
    ("NSNumberFormatter", "setTextAttributesForZero:"),
    ("NSNumberFormatter", "setThousandSeparator:"),
    ("NSNumberFormatter", "textAttributesForNegativeInfinity"),
    ("NSNumberFormatter", "textAttributesForNegativeValues"),
    ("NSNumberFormatter", "textAttributesForNil"),
    ("NSNumberFormatter", "textAttributesForNotANumber"),
    ("NSNumberFormatter", "textAttributesForPositiveInfinity"),
    ("NSNumberFormatter", "textAttributesForPositiveValues"),
    ("NSNumberFormatter", "textAttributesForZero"),
    ("NSNumberFormatter", "thousandSeparator"),
    ("NSObject", "URL:resourceDataDidBecomeAvailable:"),
    ("NSObject", "URL:resourceDidFailLoadingWithReason:"),
    ("NSObject", "URLResourceDidCancelLoading:"),
    ("NSObject", "URLResourceDidFinishLoading:"),
    ("NSObject", "allocWithZone:"),
    ("NSObject", "allowsWeakReference"),
    ("NSObject", "attemptRecoveryFromError:optionIndex:"),
    ("NSObject", "attemptRecoveryFromError:optionIndex:delegate:didRecoverSelector:contextInfo:"),
    ("NSObject", "autoContentAccessingProxy"),
    ("NSObject", "classForCoder"),
    ("NSObject", "debugDescription"),
    ("NSObject", "doesNotRecognizeSelector:"),
    ("NSObject", "fileManager:shouldProceedAfterError:"),
    ("NSObject", "fileManager:willProcessPath:"),
    ("NSObject", "finalize"),
    ("NSObject", "handleQueryWithUnboundKey:"),
    ("NSObject", "handleTakeValue:forUnboundKey:"),
    ("NSObject", "initialize"),
    ("NSObject", "instanceMethodForSelector:"),
    ("NSObject", "instanceMethodSignatureForSelector:"),
    ("NSObject", "instancesRespondToSelector:"),
    ("NSObject", "isSubclassOfClass:"),
    ("NSObject", "load"),
    ("NSObject", "methodForSelector:"),
    ("NSObject", "observationInfo"),
    ("NSObject", "performSelector:onThread:withObject:waitUntilDone:"),
    ("NSObject", "performSelector:onThread:withObject:waitUntilDone:modes:"),
    ("NSObject", "poseAsClass:"),
    ("NSObject", "replacementObjectForCoder:"),
    ("NSObject", "retainWeakReference"),
    ("NSObject", "setObservationInfo:"),
    ("NSObject", "setVersion:"),
    ("NSObject", "storedValueForKey:"),
    ("NSObject", "takeStoredValue:forKey:"),
    ("NSObject", "takeValue:forKey:"),
    ("NSObject", "takeValue:forKeyPath:"),
    ("NSObject", "takeValuesFromDictionary:"),
    ("NSObject", "unableToSetNilForKey:"),
    ("NSObject", "valuesForKeys:"),
    ("NSObject", "version"),
    ("NSOperation", "asynchronous"),
    ("NSOperation", "cancelled"),
    ("NSOperation", "concurrent"),
    ("NSOperation", "executing"),
    ("NSOperation", "finished"),
    ("NSOperation", "ready"),
    ("NSOperation", "setVoid:"),
    ("NSOperation", "void"),
    ("NSOperationQueue", "suspended"),
    ("NSOrderedCollectionChange", "changeWithObject:type:index:"),
    ("NSOrderedCollectionChange", "changeWithObject:type:index:associatedIndex:"),
    ("NSOrderedCollectionChange", "initWithObject:type:index:"),
    ("NSOrderedCollectionChange", "initWithObject:type:index:associatedIndex:"),
    ("NSOrderedCollectionDifference", "differenceByTransformingChangesWithBlock:"),
    ("NSOrderedCollectionDifference", "initWithChanges:"),
    ("NSOrderedCollectionDifference", "initWithInsert:insertedObjects:remove:removedObjects:"),
    ("NSOrderedCollectionDifference", "initWithInsert:insertedObjects:remove:removedObjects:additionalChanges:"),
    ("NSOrderedCollectionDifference", "initWithInsertIndexes:insertedObjects:removeIndexes:removedObjects:"),
    ("NSOrderedCollectionDifference", "initWithInsertIndexes:insertedObjects:removeIndexes:removedObjects:additionalChanges:"),
    ("NSOrderedCollectionDifference", "inverse"),
    ("NSOrderedCollectionDifference", "transformingChanges:"),
    ("NSOrderedCollectionDifferenceCalculationOptions", "inferMoves"),
    ("NSOrderedCollectionDifferenceCalculationOptions", "initWithRawValue:"),
    ("NSOrderedCollectionDifferenceCalculationOptions", "omitInsertedObjects"),
    ("NSOrderedCollectionDifferenceCalculationOptions", "omitRemovedObjects"),
    ("NSOrderedSet", "contains:"),
    ("NSOrderedSet", "differenceFromOrderedSet:"),
    ("NSOrderedSet", "differenceFromOrderedSet:withOptions:"),
    ("NSOrderedSet", "differenceFromOrderedSet:withOptions:usingEquivalenceTest:"),
    ("NSOrderedSet", "enumerateObjects:"),
    ("NSOrderedSet", "enumerateObjectsAt:options:using:"),
    ("NSOrderedSet", "enumerateObjectsOptions:using:"),
    ("NSOrderedSet", "filteredUsing:"),
    ("NSOrderedSet", "index:ofObjectPassingTest:"),
    ("NSOrderedSet", "indexOf:"),
    ("NSOrderedSet", "indexOf:inSortedRange:options:usingComparator:"),
    ("NSOrderedSet", "indexOfObjectAt:options:passingTest:"),
    ("NSOrderedSet", "indexOfObjectAtIndexes:options:passingTest:"),
    ("NSOrderedSet", "indexesOfObjectsAt:options:passingTest:"),
    ("NSOrderedSet", "indexesOfObjectsAtIndexes:options:passingTest:"),
    ("NSOrderedSet", "indexesOptions:ofObjectsPassingTest:"),
    ("NSOrderedSet", "initWithObject:"),
    ("NSOrderedSet", "intersects:"),
    ("NSOrderedSet", "isEqualTo:"),
    ("NSOrderedSet", "isSubsetOf:"),
    ("NSOrderedSet", "objectAt:"),
    ("NSOrderedSet", "objectsAt:"),
    ("NSOrderedSet", "orderedSetByApplyingDifference:"),
    ("NSOrderedSet", "orderedSetWithArray:range:copyItems:"),
    ("NSOrderedSet", "orderedSetWithOrderedSet:range:copyItems:"),
    ("NSOrderedSet", "orderedSetWithSet:copyItems:"),
    ("NSOrderedSet", "reversed"),
    ("NSOrderedSet", "sortedArrayComparator:"),
    ("NSOrderedSet", "sortedArrayOptions:usingComparator:"),
    ("NSOrderedSet", "sortedArrayUsing:"),
    ("NSOrderedSet", "subscript:"),
    ("NSOrthography", "defaultOrthographyForLanguage:"),
    ("NSOrthography", "dominantLanguageForScript:"),
    ("NSOrthography", "languagesForScript:"),
    ("NSOutputStream", "initToBuffer:capacity:"),
    ("NSOutputStream", "initWithURL:append:"),
    ("NSOutputStream", "outputStreamToBuffer:capacity:"),
    ("NSOutputStream", "outputStreamWithURL:append:"),
    ("NSPersonNameComponentsFormatter", "annotatedStringFromPersonNameComponents:"),
    ("NSPersonNameComponentsFormatter", "localizedStringFromPersonNameComponents:style:options:"),
    ("NSPersonNameComponentsFormatter", "phonetic"),
    ("NSPipe", "fileHandleForReading"),
    ("NSPipe", "fileHandleForWriting"),
    ("NSPipe", "pipe"),
    ("NSPointerArray", "initWithPointerFunctions:"),
    ("NSPointerArray", "insertPointer:at:"),
    ("NSPointerArray", "pointerArrayWithPointerFunctions:"),
    ("NSPointerArray", "pointerArrayWithStrongObjects"),
    ("NSPointerArray", "pointerArrayWithWeakObjects"),
    ("NSPointerArray", "pointerAt:"),
    ("NSPointerArray", "pointerFunctions"),
    ("NSPointerArray", "removePointerAt:"),
    ("NSPointerArray", "replacePointerAt:withPointer:"),
    ("NSPointerArray", "strongObjects"),
    ("NSPointerArray", "weakObjects"),
    ("NSPointerFunctions", "BOOL"),
    ("NSPointerFunctions", "NSUInteger"),
    ("NSPointerFunctions", "_Nonnull"),
    ("NSPointerFunctions", "_Nullable"),
    ("NSPointerFunctions", "acquireFunction"),
    ("NSPointerFunctions", "cStringPersonality"),
    ("NSPointerFunctions", "copyIn"),
    ("NSPointerFunctions", "descriptionFunction"),
    ("NSPointerFunctions", "hashFunction"),
    ("NSPointerFunctions", "initWithRawValue:"),
    ("NSPointerFunctions", "integerPersonality"),
    ("NSPointerFunctions", "isEqualFunction"),
    ("NSPointerFunctions", "machVirtualMemory"),
    ("NSPointerFunctions", "mallocMemory"),
    ("NSPointerFunctions", "objectPersonality"),
    ("NSPointerFunctions", "objectPointerPersonality"),
    ("NSPointerFunctions", "opaqueMemory"),
    ("NSPointerFunctions", "opaquePersonality"),
    ("NSPointerFunctions", "relinquishFunction"),
    ("NSPointerFunctions", "setBOOL:"),
    ("NSPointerFunctions", "setNSUInteger:"),
    ("NSPointerFunctions", "setVoid:"),
    ("NSPointerFunctions", "set_Nonnull:"),
    ("NSPointerFunctions", "set_Nullable:"),
    ("NSPointerFunctions", "sizeFunction"),
    ("NSPointerFunctions", "strongMemory"),
    ("NSPointerFunctions", "structPersonality"),
    ("NSPointerFunctions", "void"),
    ("NSPointerFunctions", "weakMemory"),
    ("NSPortCoder", "connection"),
    ("NSPortCoder", "decodePortObject"),
    ("NSPortCoder", "dispatch"),
    ("NSPortCoder", "encodePortObject:"),
    ("NSPortCoder", "initWithReceivePort:sendPort:components:"),
    ("NSPortCoder", "isBycopy"),
    ("NSPortCoder", "isByref"),
    ("NSPortCoder", "portCoderWithReceivePort:sendPort:components:"),
    ("NSPortDelegate", "handlePortMessage:"),
    ("NSPortNameServer", "portForName:"),
    ("NSPortNameServer", "portForName:host:"),
    ("NSPortNameServer", "registerPort:name:"),
    ("NSPortNameServer", "removePortForName:"),
    ("NSPortNameServer", "systemDefaultPortNameServer"),
    ("NSPositionalSpecifier", "evaluate"),
    ("NSPositionalSpecifier", "initWithPosition:objectSpecifier:"),
    ("NSPositionalSpecifier", "insertionContainer"),
    ("NSPositionalSpecifier", "insertionIndex"),
    ("NSPositionalSpecifier", "insertionKey"),
    ("NSPositionalSpecifier", "insertionReplaces"),
    ("NSPositionalSpecifier", "objectSpecifier"),
    ("NSPositionalSpecifier", "position"),
    ("NSPositionalSpecifier", "setInsertionClassDescription:"),
    ("NSPredicate", "allowEvaluationValidator:"),
    ("NSPredicate", "evaluateWith:"),
    ("NSPredicate", "evaluateWith:substitutionVariables:"),
    ("NSPredicate", "initWithFormat::"),
    ("NSPredicate", "initWithFormat:arguments:"),
    ("NSPredicate", "initWithFromMetadataQueryString:"),
    ("NSPredicate", "predicateFromMetadataQueryString:"),
    ("NSPredicate", "reserved"),
    ("NSPredicate", "withSubstitutionVariables:"),
    ("NSPredicateValidating", "visit:"),
    ("NSPredicateValidating", "visitExpressionKeyPath:scope:key:"),
    ("NSPresentationIntent", "blockQuoteIntentWithIdentity:nestedInsideIntent:"),
    ("NSPresentationIntent", "codeBlockIntentWithIdentity:languageHint:nestedInsideIntent:"),
    ("NSPresentationIntent", "column"),
    ("NSPresentationIntent", "columnAlignments"),
    ("NSPresentationIntent", "columnCount"),
    ("NSPresentationIntent", "headerIntentWithIdentity:level:nestedInsideIntent:"),
    ("NSPresentationIntent", "headerLevel"),
    ("NSPresentationIntent", "identity"),
    ("NSPresentationIntent", "indentationLevel"),
    ("NSPresentationIntent", "intentKind"),
    ("NSPresentationIntent", "isEquivalentToPresentationIntent:"),
    ("NSPresentationIntent", "languageHint"),
    ("NSPresentationIntent", "listItemIntentWithIdentity:ordinal:nestedInsideIntent:"),
    ("NSPresentationIntent", "orderedListIntentWithIdentity:nestedInsideIntent:"),
    ("NSPresentationIntent", "ordinal"),
    ("NSPresentationIntent", "paragraphIntentWithIdentity:nestedInsideIntent:"),
    ("NSPresentationIntent", "parentIntent"),
    ("NSPresentationIntent", "row"),
    ("NSPresentationIntent", "tableCellIntentWithIdentity:column:nestedInsideIntent:"),
    ("NSPresentationIntent", "tableHeaderRowIntentWithIdentity:nestedInsideIntent:"),
    ("NSPresentationIntent", "tableIntentWithIdentity:columnCount:alignments:nestedInsideIntent:"),
    ("NSPresentationIntent", "tableRowIntentWithIdentity:row:nestedInsideIntent:"),
    ("NSPresentationIntent", "thematicBreakIntentWithIdentity:nestedInsideIntent:"),
    ("NSPresentationIntent", "unorderedListIntentWithIdentity:nestedInsideIntent:"),
    ("NSProcessInfo", "iOSAppOnMac"),
    ("NSProcessInfo", "lowPowerModeEnabled"),
    ("NSProcessInfo", "macCatalystApp"),
    ("NSProcessInfo", "operatingSystem"),
    ("NSProcessInfo", "operatingSystemName"),
    ("NSProcessInfo", "setAutomaticTerminationSupportEnabled:"),
    ("NSProgress", "addSubscriberForFileURL:withPublishingHandler:"),
    ("NSProgress", "cancellable"),
    ("NSProgress", "cancelled"),
    ("NSProgress", "discreteProgressWithTotalUnitCount:"),
    ("NSProgress", "fileOperationKind"),
    ("NSProgress", "fileURL"),
    ("NSProgress", "finished"),
    ("NSProgress", "indeterminate"),
    ("NSProgress", "old"),
    ("NSProgress", "pausable"),
    ("NSProgress", "paused"),
    ("NSProgress", "performAsCurrentWithPendingUnitCount:usingBlock:"),
    ("NSProgress", "progressWithTotalUnitCount:parent:pendingUnitCount:"),
    ("NSProgress", "removeSubscriber:"),
    ("NSProgress", "setEstimatedTimeRemaining:"),
    ("NSProgress", "setFileCompletedCount:"),
    ("NSProgress", "setFileOperationKind:"),
    ("NSProgress", "setFileTotalCount:"),
    ("NSProgress", "setFileURL:"),
    ("NSProgress", "setLocalizedAdditionalDescription:"),
    ("NSProgress", "setLocalizedDescription:"),
    ("NSProgress", "setThroughput:"),
    ("NSProgress", "setVoid:"),
    ("NSProgress", "void"),
    ("NSProgressReporting", "progress"),
    ("NSPropertyListSerialization", "dataFromPropertyList:format:errorDescription:"),
    ("NSPropertyListSerialization", "propertyListFromData:mutabilityOption:format:errorDescription:"),
    ("NSPropertySpecifier", "initWithCoder:"),
    ("NSPropertySpecifier", "initWithContainerClassDescription:containerSpecifier:key:"),
    ("NSProtocolChecker", "initWithTarget:protocol:"),
    ("NSProtocolChecker", "protocol"),
    ("NSProtocolChecker", "protocolCheckerWithTarget:protocol:"),
    ("NSProtocolChecker", "target"),
    ("NSProxy", "allocWithZone:"),
    ("NSProxy", "allowsWeakReference"),
    ("NSProxy", "debugDescription"),
    ("NSProxy", "finalize"),
    ("NSProxy", "forwardInvocation:"),
    ("NSProxy", "isa"),
    ("NSProxy", "methodSignatureForSelector:"),
    ("NSProxy", "respondsTo:"),
    ("NSProxy", "retainWeakReference"),
    ("NSQuitCommand", "saveOptions"),
    ("NSRandomSpecifier", "initWithCoder:"),
    ("NSRandomSpecifier", "initWithContainerClassDescription:containerSpecifier:key:"),
    ("NSRangeSpecifier", "endSpecifier"),
    ("NSRangeSpecifier", "initWithCoder:"),
    ("NSRangeSpecifier", "initWithContainerClassDescription:containerSpecifier:key:start:end:"),
    ("NSRangeSpecifier", "initWithContainerClassDescription:containerSpecifier:key:startSpecifier:endSpecifier:"),
    ("NSRangeSpecifier", "startSpecifier"),
    ("NSRectEdge", "initWithRawValue:"),
    ("NSRectEdge", "initWithRectEdge:"),
    ("NSRectEdge", "maxX"),
    ("NSRectEdge", "maxY"),
    ("NSRectEdge", "minX"),
    ("NSRectEdge", "minY"),
    ("NSRecursiveLock", "lockBefore:"),
    ("NSRecursiveLock", "try"),
    ("NSRegularExpression", "anchorsMatchLines"),
    ("NSRegularExpression", "caseInsensitive"),
    ("NSRegularExpression", "dotMatchesLineSeparators"),
    ("NSRegularExpression", "enumerateMatchesIn:options:range:using:"),
    ("NSRegularExpression", "escapedPatternFor:"),
    ("NSRegularExpression", "escapedTemplateFor:"),
    ("NSRegularExpression", "firstMatchIn:options:range:"),
    ("NSRegularExpression", "initWithPattern:options:"),
    ("NSRegularExpression", "matchesIn:options:range:"),
    ("NSRegularExpression", "numberOfMatchesIn:options:range:"),
    ("NSRegularExpression", "rangeOfFirstMatchIn:options:range:"),
    ("NSRegularExpression", "replaceMatchesIn:options:range:withTemplate:"),
    ("NSRegularExpression", "replacementStringFor:in:offset:template:"),
    ("NSRegularExpression", "reportCompletion"),
    ("NSRegularExpression", "reportProgress"),
    ("NSRegularExpression", "stringByReplacingMatchesIn:options:range:withTemplate:"),
    ("NSRegularExpression", "useUnicodeWordBoundaries"),
    ("NSRelativeDateTimeFormatter", "localizedStringFromTimeInterval:"),
    ("NSRelativeSpecifier", "baseSpecifier"),
    ("NSRelativeSpecifier", "initWithCoder:"),
    ("NSRelativeSpecifier", "initWithContainerClassDescription:containerSpecifier:key:relativePosition:baseSpecifier:"),
    ("NSRelativeSpecifier", "relativePosition"),
    ("NSRunLoop", "configureAsServer"),
    ("NSRunLoop", "performBlock:"),
    ("NSRunLoop", "performInModes:block:"),
    ("NSSaveOptions", "ask"),
    ("NSSaveOptions", "initWithRawValue:"),
    ("NSSaveOptions", "no"),
    ("NSSaveOptions", "yes"),
    ("NSScanner", "_NS_SCANNER_DEPRECATED_FOR_SWIFT_ONLY_WITH_REPLACEMENT"),
    ("NSScanner", "atEnd"),
    ("NSScanner", "set_NS_SCANNER_DEPRECATED_FOR_SWIFT_ONLY_WITH_REPLACEMENT:"),
    ("NSScriptClassDescription", "appleEventCode"),
    ("NSScriptClassDescription", "appleEventCodeForKey:"),
    ("NSScriptClassDescription", "className"),
    ("NSScriptClassDescription", "defaultSubcontainerAttributeKey"),
    ("NSScriptClassDescription", "forKey:"),
    ("NSScriptClassDescription", "hasOrderedToManyRelationshipForKey:"),
    ("NSScriptClassDescription", "hasPropertyForKey:"),
    ("NSScriptClassDescription", "hasReadablePropertyForKey:"),
    ("NSScriptClassDescription", "hasWritablePropertyForKey:"),
    ("NSScriptClassDescription", "implementationClassName"),
    ("NSScriptClassDescription", "initWithFor:"),
    ("NSScriptClassDescription", "initWithSuiteName:className:dictionary:"),
    ("NSScriptClassDescription", "isLocationRequiredToCreateForKey:"),
    ("NSScriptClassDescription", "isReadOnlyKey:"),
    ("NSScriptClassDescription", "keyWithAppleEventCode:"),
    ("NSScriptClassDescription", "matchesAppleEventCode:"),
    ("NSScriptClassDescription", "selectorForCommand:"),
    ("NSScriptClassDescription", "suiteName"),
    ("NSScriptClassDescription", "supportsCommand:"),
    ("NSScriptClassDescription", "typeForKey:"),
    ("NSScriptCoercionHandler", "coerceValue:to:"),
    ("NSScriptCoercionHandler", "registerCoercer:selector:toConvertFrom:to:"),
    ("NSScriptCoercionHandler", "shared"),
    ("NSScriptCommand", "appleEvent"),
    ("NSScriptCommand", "arguments"),
    ("NSScriptCommand", "commandDescription"),
    ("NSScriptCommand", "current"),
    ("NSScriptCommand", "directParameter"),
    ("NSScriptCommand", "evaluatedArguments"),
    ("NSScriptCommand", "evaluatedReceivers"),
    ("NSScriptCommand", "execute"),
    ("NSScriptCommand", "initWithCommandDescription:"),
    ("NSScriptCommand", "isWellFormed"),
    ("NSScriptCommand", "performDefaultImplementation"),
    ("NSScriptCommand", "receiversSpecifier"),
    ("NSScriptCommand", "resumeExecutionWithResult:"),
    ("NSScriptCommand", "scriptErrorExpectedTypeDescriptor"),
    ("NSScriptCommand", "scriptErrorNumber"),
    ("NSScriptCommand", "scriptErrorOffendingObjectDescriptor"),
    ("NSScriptCommand", "scriptErrorString"),
    ("NSScriptCommand", "suspendExecution"),
    ("NSScriptCommandDescription", "appleEventClassCode"),
    ("NSScriptCommandDescription", "appleEventCode"),
    ("NSScriptCommandDescription", "appleEventCodeForArgumentWithName:"),
    ("NSScriptCommandDescription", "appleEventCodeForReturnType"),
    ("NSScriptCommandDescription", "argumentNames"),
    ("NSScriptCommandDescription", "commandClassName"),
    ("NSScriptCommandDescription", "commandName"),
    ("NSScriptCommandDescription", "createCommandInstance"),
    ("NSScriptCommandDescription", "createCommandInstanceWith:"),
    ("NSScriptCommandDescription", "initWithSuiteName:commandName:dictionary:"),
    ("NSScriptCommandDescription", "isOptionalArgumentWithName:"),
    ("NSScriptCommandDescription", "returnType"),
    ("NSScriptCommandDescription", "suiteName"),
    ("NSScriptCommandDescription", "typeForArgumentWithName:"),
    ("NSScriptExecutionContext", "objectBeingTested"),
    ("NSScriptExecutionContext", "rangeContainerObject"),
    ("NSScriptExecutionContext", "shared"),
    ("NSScriptExecutionContext", "topLevelObject"),
    ("NSScriptObjectSpecifier", "child"),
    ("NSScriptObjectSpecifier", "container"),
    ("NSScriptObjectSpecifier", "containerClassDescription"),
    ("NSScriptObjectSpecifier", "containerIsObjectBeingTested"),
    ("NSScriptObjectSpecifier", "containerIsRangeContainerObject"),
    ("NSScriptObjectSpecifier", "descriptor"),
    ("NSScriptObjectSpecifier", "evaluationError"),
    ("NSScriptObjectSpecifier", "evaluationErrorNumber"),
    ("NSScriptObjectSpecifier", "indicesOfObjectsByEvaluatingWithContainer:count:"),
    ("NSScriptObjectSpecifier", "initWithContainerClassDescription:containerSpecifier:key:"),
    ("NSScriptObjectSpecifier", "initWithContainerSpecifier:key:"),
    ("NSScriptObjectSpecifier", "initWithDescriptor:"),
    ("NSScriptObjectSpecifier", "key"),
    ("NSScriptObjectSpecifier", "keyClassDescription"),
    ("NSScriptObjectSpecifier", "objectsByEvaluatingSpecifier"),
    ("NSScriptObjectSpecifier", "objectsByEvaluatingWithContainers:"),
    ("NSScriptSuiteRegistry", "aeteResource:"),
    ("NSScriptSuiteRegistry", "appleEventCodeForSuite:"),
    ("NSScriptSuiteRegistry", "bundleForSuite:"),
    ("NSScriptSuiteRegistry", "classDescriptionWithAppleEventCode:"),
    ("NSScriptSuiteRegistry", "classDescriptionsInSuite:"),
    ("NSScriptSuiteRegistry", "commandDescriptionWithAppleEventClass:andAppleEventCode:"),
    ("NSScriptSuiteRegistry", "commandDescriptionsInSuite:"),
    ("NSScriptSuiteRegistry", "loadSuiteWith:from:"),
    ("NSScriptSuiteRegistry", "loadSuitesFrom:"),
    ("NSScriptSuiteRegistry", "register:"),
    ("NSScriptSuiteRegistry", "setShared:"),
    ("NSScriptSuiteRegistry", "shared"),
    ("NSScriptSuiteRegistry", "suiteForAppleEventCode:"),
    ("NSScriptSuiteRegistry", "suiteNames"),
    ("NSScriptWhoseTest", "isTrue"),
    ("NSSecureCoding", "supportsSecureCoding"),
    ("NSSecureUnarchiveFromDataTransformer", "allowedTopLevelClasses"),
    ("NSSet", "adding:"),
    ("NSSet", "addingObjectsFrom:"),
    ("NSSet", "contains:"),
    ("NSSet", "enumerateIndexPathsOptions:using:"),
    ("NSSet", "enumerateObjects:"),
    ("NSSet", "enumerateObjectsOptions:using:"),
    ("NSSet", "filteredUsing:"),
    ("NSSet", "initWithCollectionViewIndexPath:"),
    ("NSSet", "initWithCollectionViewIndexPaths:"),
    ("NSSet", "initWithObject:"),
    ("NSSet", "intersects:"),
    ("NSSet", "isEqualTo:"),
    ("NSSet", "isSubsetOf:"),
    ("NSSet", "objectsOptions:passingTest:"),
    ("NSSet", "sortedArrayUsing:"),
    ("NSSetCommand", "keySpecifier"),
    ("NSSetCommand", "setReceiversSpecifier:"),
    ("NSSimpleCString", "bytes"),
    ("NSSimpleCString", "numBytes"),
    ("NSSocketPort", "address"),
    ("NSSocketPort", "initRemoteWithProtocolFamily:socketType:protocol:address:"),
    ("NSSocketPort", "initRemoteWithTCPPort:host:"),
    ("NSSocketPort", "initWithProtocolFamily:socketType:protocol:address:"),
    ("NSSocketPort", "initWithProtocolFamily:socketType:protocol:socket:"),
    ("NSSocketPort", "initWithTCPPort:"),
    ("NSSocketPort", "protocol"),
    ("NSSocketPort", "protocolFamily"),
    ("NSSocketPort", "socket"),
    ("NSSocketPort", "socketType"),
    ("NSSocketPortNameServer", "defaultNameServerPortNumber"),
    ("NSSocketPortNameServer", "portForName:"),
    ("NSSocketPortNameServer", "portForName:host:"),
    ("NSSocketPortNameServer", "portForName:host:nameServerPortNumber:"),
    ("NSSocketPortNameServer", "registerPort:name:"),
    ("NSSocketPortNameServer", "registerPort:name:nameServerPortNumber:"),
    ("NSSocketPortNameServer", "removePortForName:"),
    ("NSSocketPortNameServer", "sharedInstance"),
    ("NSSortDescriptor", "comparator"),
    ("NSSortDescriptor", "compare:to:"),
    ("NSSortDescriptor", "initWithKey:ascending:comparator:"),
    ("NSSortDescriptor", "initWithKeyPath:ascending:comparator:"),
    ("NSSortDescriptor", "sortDescriptorWithKey:ascending:comparator:"),
    ("NSSortOptions", "concurrent"),
    ("NSSortOptions", "initWithRawValue:"),
    ("NSSortOptions", "stable"),
    ("NSSpecifierTest", "initWithObjectSpecifier:comparisonOperator:test:"),
    ("NSSpecifierTest", "initWithObjectSpecifier:comparisonOperator:testObject:"),
    ("NSSpecifierTest", "isTrue"),
    ("NSSpellServer", "delegate"),
    ("NSSpellServer", "isWordInUserDictionaries:caseSensitive:"),
    ("NSSpellServer", "registerLanguage:byVendor:"),
    ("NSSpellServer", "run"),
    ("NSSpellServerDelegate", "spellServer:check:offset:types:options:orthography:wordCount:"),
    ("NSSpellServerDelegate", "spellServer:checkGrammarIn:language:details:"),
    ("NSSpellServerDelegate", "spellServer:didForgetWord:inLanguage:"),
    ("NSSpellServerDelegate", "spellServer:didLearnWord:inLanguage:"),
    ("NSSpellServerDelegate", "spellServer:findMisspelledWordIn:language:wordCount:countOnly:"),
    ("NSSpellServerDelegate", "spellServer:recordResponse:toCorrection:forWord:language:"),
    ("NSSpellServerDelegate", "spellServer:suggestCompletionsForPartialWordRange:in:language:"),
    ("NSSpellServerDelegate", "spellServer:suggestGuessesForWord:inLanguage:"),
    ("NSStream", "getBoundStreamsWithBufferSize:inputStream:outputStream:"),
    ("NSStream", "getStreamsToHost:port:inputStream:outputStream:"),
    ("NSStreamDelegate", "stream:handleEvent:"),
    ("NSString", "abbreviatingWithTildeInPath"),
    ("NSString", "absolutePath"),
    ("NSString", "addingPercentEncodingWithAllowedCharacters:"),
    ("NSString", "addingPercentEscapesUsing:"),
    ("NSString", "appending:"),
    ("NSString", "appendingFormat::"),
    ("NSString", "appendingPathComponent:"),
    ("NSString", "appendingPathComponent:conformingTo:"),
    ("NSString", "appendingPathExtension:"),
    ("NSString", "appendingPathExtensionFor:"),
    ("NSString", "applyingTransform:reverse:"),
    ("NSString", "boundingRectWith:options:attributes:"),
    ("NSString", "boundingRectWith:options:attributes:context:"),
    ("NSString", "cString"),
    ("NSString", "cStringLength"),
    ("NSString", "cStringUsing:"),
    ("NSString", "canBeConvertedTo:"),
    ("NSString", "capitalized"),
    ("NSString", "capitalizedStringWithLocale:"),
    ("NSString", "capitalizedWith:"),
    ("NSString", "characterAt:"),
    ("NSString", "commonPrefixWith:options:"),
    ("NSString", "completePathInto:caseSensitive:matchesInto:filterTypes:"),
    ("NSString", "componentsSeparatedBy:"),
    ("NSString", "contains:"),
    ("NSString", "customPlaygroundQuickLook"),
    ("NSString", "dataUsing:"),
    ("NSString", "dataUsing:allowLossyConversion:"),
    ("NSString", "deferredLocalizedIntentsStringWith::"),
    ("NSString", "deferredLocalizedIntentsStringWith:table::"),
    ("NSString", "deferredLocalizedIntentsStringWith:table:arguments:"),
    ("NSString", "deferredLocalizedIntentsStringWithFormat:"),
    ("NSString", "deferredLocalizedIntentsStringWithFormat:fromTable:"),
    ("NSString", "deferredLocalizedIntentsStringWithFormat:fromTable:arguments:"),
    ("NSString", "deletingLastPathComponent"),
    ("NSString", "deletingPathExtension"),
    ("NSString", "drawAt:withAttributes:"),
    ("NSString", "drawAtPoint:forWidth:withFont:fontSize:lineBreakMode:baselineAdjustment:"),
    ("NSString", "drawAtPoint:forWidth:withFont:lineBreakMode:"),
    ("NSString", "drawAtPoint:forWidth:withFont:minFontSize:actualFontSize:lineBreakMode:baselineAdjustment:"),
    ("NSString", "drawAtPoint:withFont:"),
    ("NSString", "drawIn:withAttributes:"),
    ("NSString", "drawInRect:withFont:"),
    ("NSString", "drawInRect:withFont:lineBreakMode:"),
    ("NSString", "drawInRect:withFont:lineBreakMode:alignment:"),
    ("NSString", "drawWith:options:attributes:"),
    ("NSString", "drawWith:options:attributes:context:"),
    ("NSString", "enumerateLines:"),
    ("NSString", "enumerateLinguisticTagsIn:scheme:options:orthography:using:"),
    ("NSString", "enumerateLinguisticTagsInRange:scheme:options:orthography:usingBlock:"),
    ("NSString", "enumerateSubstringsIn:options:using:"),
    ("NSString", "expandingTildeInPath"),
    ("NSString", "foldingOptions:locale:"),
    ("NSString", "getBytes:maxLength:usedLength:encoding:options:range:remaining:"),
    ("NSString", "getCString:"),
    ("NSString", "getCString:maxLength:"),
    ("NSString", "getCString:maxLength:range:remaining:"),
    ("NSString", "getCString:maxLength:range:remainingRange:"),
    ("NSString", "getLineStart:end:contentsEnd:for:"),
    ("NSString", "getParagraphStart:end:contentsEnd:for:"),
    ("NSString", "initWithBytesNoCopy:length:encoding:deallocator:"),
    ("NSString", "initWithCString:length:"),
    ("NSString", "initWithCStringNoCopy:length:freeWhenDone:"),
    ("NSString", "initWithCharactersNoCopy:length:deallocator:"),
    ("NSString", "initWithContentsOf:"),
    ("NSString", "initWithContentsOf:encoding:"),
    ("NSString", "initWithContentsOf:usedEncoding:"),
    ("NSString", "initWithContentsOfFile:encoding:"),
    ("NSString", "initWithContentsOfFile:usedEncoding:"),
    ("NSString", "initWithFormat::"),
    ("NSString", "initWithFormat:locale::"),
    ("NSString", "initWithUtf8String:"),
    ("NSString", "initWithValidatedFormat:validFormatSpecifiers:arguments:error:"),
    ("NSString", "initWithValidatedFormat:validFormatSpecifiers:error:"),
    ("NSString", "initWithValidatedFormat:validFormatSpecifiers:locale:arguments:error:"),
    ("NSString", "initWithValidatedFormat:validFormatSpecifiers:locale:error:"),
    ("NSString", "isEqualTo:"),
    ("NSString", "lengthOfBytesUsing:"),
    ("NSString", "lineRangeFor:"),
    ("NSString", "linguisticTagsIn:scheme:options:orthography:tokenRanges:"),
    ("NSString", "linguisticTagsInRange:scheme:options:orthography:tokenRanges:"),
    ("NSString", "localizedCapitalized"),
    ("NSString", "localizedCaseInsensitiveContains:"),
    ("NSString", "localizedCaseInsensitiveContainsString:"),
    ("NSString", "localizedLowercase"),
    ("NSString", "localizedNameOf:"),
    ("NSString", "localizedStandardContains:"),
    ("NSString", "localizedStandardRangeOf:"),
    ("NSString", "localizedStandardRangeOfString:"),
    ("NSString", "localizedStringWithFormat::"),
    ("NSString", "localizedStringWithValidatedFormat:validFormatSpecifiers:error:"),
    ("NSString", "localizedUppercase"),
    ("NSString", "localizedUserNotificationStringForKey:arguments:"),
    ("NSString", "lossyCString"),
    ("NSString", "lowercaseStringWithLocale:"),
    ("NSString", "lowercased"),
    ("NSString", "lowercasedWith:"),
    ("NSString", "maximumLengthOfBytesUsing:"),
    ("NSString", "paddingToLength:withPad:startingAt:"),
    ("NSString", "paragraphRangeFor:"),
    ("NSString", "rangeOf:"),
    ("NSString", "rangeOf:options:"),
    ("NSString", "rangeOf:options:range:"),
    ("NSString", "rangeOf:options:range:locale:"),
    ("NSString", "rangeOfCharacterFrom:"),
    ("NSString", "rangeOfCharacterFrom:options:"),
    ("NSString", "rangeOfCharacterFrom:options:range:"),
    ("NSString", "rangeOfComposedCharacterSequenceAt:"),
    ("NSString", "rangeOfComposedCharacterSequencesFor:"),
    ("NSString", "removingPercentEncoding"),
    ("NSString", "replacingCharactersIn:with:"),
    ("NSString", "replacingOccurrencesOf:with:"),
    ("NSString", "replacingOccurrencesOf:with:options:range:"),
    ("NSString", "replacingPercentEscapesUsing:"),
    ("NSString", "resolvingSymlinksInPath"),
    ("NSString", "sizeWithAttributes:"),
    ("NSString", "sizeWithFont:"),
    ("NSString", "sizeWithFont:constrainedToSize:"),
    ("NSString", "sizeWithFont:constrainedToSize:lineBreakMode:"),
    ("NSString", "sizeWithFont:forWidth:lineBreakMode:"),
    ("NSString", "sizeWithFont:minFontSize:actualFontSize:forWidth:lineBreakMode:"),
    ("NSString", "sr_sensorForDeletionRecordsFromSensor"),
    ("NSString", "standardizingPath"),
    ("NSString", "stringEncodingFor:encodingOptions:convertedString:usedLossyConversion:"),
    ("NSString", "stringEncodingForData:encodingOptions:convertedString:usedLossyConversion:"),
    ("NSString", "stringWithCString:length:"),
    ("NSString", "stringWithContentsOf:"),
    ("NSString", "stringWithValidatedFormat:validFormatSpecifiers:error:"),
    ("NSString", "substringFrom:"),
    ("NSString", "substringTo:"),
    ("NSString", "substringWith:"),
    ("NSString", "trimmingCharactersIn:"),
    ("NSString", "uppercaseStringWithLocale:"),
    ("NSString", "uppercased"),
    ("NSString", "uppercasedWith:"),
    ("NSString", "utf8String"),
    ("NSString", "writeTo:atomically:"),
    ("NSString", "writeTo:atomically:encoding:"),
    ("NSString", "writeToFile:atomically:encoding:"),
    ("NSSwappedDouble", "initWithV:"),
    ("NSSwappedDouble", "v"),
    ("NSSwappedFloat", "initWithV:"),
    ("NSSwappedFloat", "v"),
    ("NSTermOfAddress", "currentUser"),
    ("NSTermOfAddress", "feminine"),
    ("NSTermOfAddress", "languageIdentifier"),
    ("NSTermOfAddress", "localizedForLanguageIdentifier:withPronouns:"),
    ("NSTermOfAddress", "masculine"),
    ("NSTermOfAddress", "neutral"),
    ("NSTermOfAddress", "pronouns"),
    ("NSTextCheckingKey", "airline"),
    ("NSTextCheckingKey", "city"),
    ("NSTextCheckingKey", "country"),
    ("NSTextCheckingKey", "flight"),
    ("NSTextCheckingKey", "initWithRawValue:"),
    ("NSTextCheckingKey", "jobTitle"),
    ("NSTextCheckingKey", "name"),
    ("NSTextCheckingKey", "organization"),
    ("NSTextCheckingKey", "phone"),
    ("NSTextCheckingKey", "state"),
    ("NSTextCheckingKey", "street"),
    ("NSTextCheckingKey", "zip"),
    ("NSTextCheckingResult", "addressCheckingResultRange:components:"),
    ("NSTextCheckingResult", "addressCheckingResultWithRange:components:"),
    ("NSTextCheckingResult", "adjustingRangesOffset:"),
    ("NSTextCheckingResult", "alternativeStrings"),
    ("NSTextCheckingResult", "correctionCheckingResultRange:replacementString:"),
    ("NSTextCheckingResult", "correctionCheckingResultRange:replacementString:alternativeStrings:"),
    ("NSTextCheckingResult", "correctionCheckingResultWithRange:replacementString:alternativeStrings:"),
    ("NSTextCheckingResult", "dashCheckingResultRange:replacementString:"),
    ("NSTextCheckingResult", "dateCheckingResultRange:date:"),
    ("NSTextCheckingResult", "dateCheckingResultRange:date:timeZone:duration:"),
    ("NSTextCheckingResult", "dateCheckingResultWithRange:date:timeZone:duration:"),
    ("NSTextCheckingResult", "grammarCheckingResultRange:details:"),
    ("NSTextCheckingResult", "grammarCheckingResultWithRange:details:"),
    ("NSTextCheckingResult", "link"),
    ("NSTextCheckingResult", "linkCheckingResultRange:url:"),
    ("NSTextCheckingResult", "orthographyCheckingResultRange:orthography:"),
    ("NSTextCheckingResult", "phoneNumberCheckingResultRange:phoneNumber:"),
    ("NSTextCheckingResult", "quoteCheckingResultRange:replacementString:"),
    ("NSTextCheckingResult", "rangeAt:"),
    ("NSTextCheckingResult", "regularExpressionCheckingResultRanges:count:regularExpression:"),
    ("NSTextCheckingResult", "replacementCheckingResultRange:replacementString:"),
    ("NSTextCheckingResult", "resultByAdjustingRangesWithOffset:"),
    ("NSTextCheckingResult", "spellCheckingResultRange:"),
    ("NSTextCheckingResult", "transitInformationCheckingResultRange:components:"),
    ("NSTextCheckingResult", "transitInformationCheckingResultWithRange:components:"),
    ("NSTextCheckingResult", "url"),
    ("NSThread", "cancelled"),
    ("NSThread", "executing"),
    ("NSThread", "exit"),
    ("NSThread", "finished"),
    ("NSThread", "main"),
    ("NSTimeZone", "abbreviationFor:"),
    ("NSTimeZone", "data"),
    ("NSTimeZone", "daylightSavingTime"),
    ("NSTimeZone", "daylightSavingTimeOffsetFor:"),
    ("NSTimeZone", "default"),
    ("NSTimeZone", "initWithAbbreviation:"),
    ("NSTimeZone", "initWithForSecondsFromGMT:"),
    ("NSTimeZone", "initWithName:data:"),
    ("NSTimeZone", "isDaylightSavingTimeFor:"),
    ("NSTimeZone", "isEqualTo:"),
    ("NSTimeZone", "local"),
    ("NSTimeZone", "localizedName:locale:"),
    ("NSTimeZone", "nextDaylightSavingTimeTransitionAfter:"),
    ("NSTimeZone", "secondsFromGMTFor:"),
    ("NSTimeZone", "setAbbreviationDictionary:"),
    ("NSTimeZone", "system"),
    ("NSTimeZone", "timeZoneDataVersion"),
    ("NSTimeZone", "timeZoneWithName:data:"),
    ("NSTimer", "scheduledTimerWithTimeInterval:invocation:repeats:"),
    ("NSTimer", "timerWithTimeInterval:invocation:repeats:"),
    ("NSTimer", "valid"),
    ("NSURL", "URLByResolvingAliasFileAtURL:options:error:"),
    ("NSURL", "URLHandleUsingCache:"),
    ("NSURL", "absoluteURLWithDataRepresentation:relativeTo:"),
    ("NSURL", "absoluteURLWithDataRepresentation:relativeToURL:"),
    ("NSURL", "appendingPathComponent:"),
    ("NSURL", "appendingPathComponent:conformingTo:"),
    ("NSURL", "appendingPathComponent:isDirectory:"),
    ("NSURL", "appendingPathExtension:"),
    ("NSURL", "appendingPathExtensionFor:"),
    ("NSURL", "bookmarkDataOptions:includingResourceValuesForKeys:relativeTo:"),
    ("NSURL", "bookmarkDataWithContentsOf:"),
    ("NSURL", "checkPromisedItemIsReachableAndReturnError:"),
    ("NSURL", "customPlaygroundQuickLook"),
    ("NSURL", "deletingLastPathComponent"),
    ("NSURL", "deletingPathExtension"),
    ("NSURL", "fileURLWithFileSystemRepresentation:isDirectory:relativeTo:"),
    ("NSURL", "fileURLWithFileSystemRepresentation:isDirectory:relativeToURL:"),
    ("NSURL", "fileURLWithPath:isDirectory:relativeTo:"),
    ("NSURL", "fileURLWithPath:relativeTo:"),
    ("NSURL", "getPromisedItemResourceValue:forKey:"),
    ("NSURL", "getPromisedItemResourceValue:forKey:error:"),
    ("NSURL", "getResourceValue:forKey:"),
    ("NSURL", "initAbsoluteURLWithDataRepresentation:relativeToURL:"),
    ("NSURL", "initByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:"),
    ("NSURL", "initFileURLWithFileSystemRepresentation:isDirectory:relativeToURL:"),
    ("NSURL", "initFileURLWithPath:isDirectory:relativeToURL:"),
    ("NSURL", "initFileURLWithPath:relativeToURL:"),
    ("NSURL", "initWithAbsoluteURLWithDataRepresentation:relativeTo:"),
    ("NSURL", "initWithAbsoluteURLWithDataRepresentation:relativeToURL:"),
    ("NSURL", "initWithByResolvingAliasFileAtURL:options:"),
    ("NSURL", "initWithByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:"),
    ("NSURL", "initWithDataRepresentation:relativeTo:"),
    ("NSURL", "initWithFileURLWithFileSystemRepresentation:isDirectory:relativeTo:"),
    ("NSURL", "initWithFileURLWithFileSystemRepresentation:isDirectory:relativeToURL:"),
    ("NSURL", "initWithFileURLWithPath:"),
    ("NSURL", "initWithFileURLWithPath:isDirectory:"),
    ("NSURL", "initWithFileURLWithPath:isDirectory:relativeTo:"),
    ("NSURL", "initWithFileURLWithPath:isDirectory:relativeToURL:"),
    ("NSURL", "initWithFileURLWithPath:relativeTo:"),
    ("NSURL", "initWithFileURLWithPath:relativeToURL:"),
    ("NSURL", "initWithFromPasteboard:"),
    ("NSURL", "initWithResolvingAliasFileAt:options:"),
    ("NSURL", "initWithResolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:"),
    ("NSURL", "initWithString:encodingInvalidCharacters:"),
    ("NSURL", "initWithString:relativeTo:"),
    ("NSURL", "loadResourceDataNotifyingClient:usingCache:"),
    ("NSURL", "promisedItemResourceValuesForKeys:"),
    ("NSURL", "promisedItemResourceValuesForKeys:error:"),
    ("NSURL", "propertyForKey:"),
    ("NSURL", "resolvingSymlinksInPath"),
    ("NSURL", "resourceDataUsingCache:"),
    ("NSURL", "resourceValuesForKeys:"),
    ("NSURL", "resourceValuesForKeys:fromBookmarkData:"),
    ("NSURL", "setProperty:forKey:"),
    ("NSURL", "setResourceData:"),
    ("NSURL", "setResourceValue:forKey:"),
    ("NSURL", "setResourceValues:"),
    ("NSURL", "standardized"),
    ("NSURL", "standardizingPath"),
    ("NSURL", "writeBookmarkData:to:options:"),
    ("NSURL", "writeBookmarkData:toURL:options:error:"),
    ("NSURL", "writeTo:"),
    ("NSURLAuthenticationChallenge", "initWithAuthenticationChallenge:sender:"),
    ("NSURLAuthenticationChallengeSender", "cancelAuthenticationChallenge:"),
    ("NSURLAuthenticationChallengeSender", "continueWithoutCredentialForAuthenticationChallenge:"),
    ("NSURLAuthenticationChallengeSender", "performDefaultHandlingForAuthenticationChallenge:"),
    ("NSURLAuthenticationChallengeSender", "rejectProtectionSpaceAndContinueWithChallenge:"),
    ("NSURLAuthenticationChallengeSender", "useCredential:forAuthenticationChallenge:"),
    ("NSURLCache", "removeCachedResponsesSinceDate:"),
    ("NSURLComponents", "initWithUrl:resolvingAgainstBaseURL:"),
    ("NSURLComponents", "url"),
    ("NSURLComponents", "urlRelativeTo:"),
    ("NSURLConnection", "canHandle:"),
    ("NSURLConnection", "canHandleRequest:"),
    ("NSURLConnection", "cancel"),
    ("NSURLConnection", "connectionWithRequest:delegate:"),
    ("NSURLConnection", "currentRequest"),
    ("NSURLConnection", "initWithRequest:delegate:"),
    ("NSURLConnection", "initWithRequest:delegate:startImmediately:"),
    ("NSURLConnection", "originalRequest"),
    ("NSURLConnection", "scheduleIn:forMode:"),
    ("NSURLConnection", "scheduleInRunLoop:forMode:"),
    ("NSURLConnection", "sendAsynchronousRequest:queue:completionHandler:"),
    ("NSURLConnection", "sendSynchronousRequest:returning:"),
    ("NSURLConnection", "sendSynchronousRequest:returningResponse:error:"),
    ("NSURLConnection", "setDelegateQueue:"),
    ("NSURLConnection", "start"),
    ("NSURLConnection", "unscheduleFrom:forMode:"),
    ("NSURLConnection", "unscheduleFromRunLoop:forMode:"),
    ("NSURLConnectionDataDelegate", "connection:didReceive:"),
    ("NSURLConnectionDataDelegate", "connection:didReceiveData:"),
    ("NSURLConnectionDataDelegate", "connection:didReceiveResponse:"),
    ("NSURLConnectionDataDelegate", "connection:didSendBodyData:totalBytesWritten:totalBytesExpectedToWrite:"),
    ("NSURLConnectionDataDelegate", "connection:needNewBodyStream:"),
    ("NSURLConnectionDataDelegate", "connection:willCacheResponse:"),
    ("NSURLConnectionDataDelegate", "connection:willSend:redirectResponse:"),
    ("NSURLConnectionDataDelegate", "connection:willSendRequest:redirectResponse:"),
    ("NSURLConnectionDataDelegate", "connectionDidFinishLoading:"),
    ("NSURLConnectionDelegate", "connection:canAuthenticateAgainstProtectionSpace:"),
    ("NSURLConnectionDelegate", "connection:didCancel:"),
    ("NSURLConnectionDelegate", "connection:didCancelAuthenticationChallenge:"),
    ("NSURLConnectionDelegate", "connection:didFailWithError:"),
    ("NSURLConnectionDelegate", "connection:didReceive:"),
    ("NSURLConnectionDelegate", "connection:didReceiveAuthenticationChallenge:"),
    ("NSURLConnectionDelegate", "connection:willSendRequestFor:"),
    ("NSURLConnectionDelegate", "connection:willSendRequestForAuthenticationChallenge:"),
    ("NSURLConnectionDelegate", "connectionShouldUseCredentialStorage:"),
    ("NSURLConnectionDownloadDelegate", "connection:didWriteData:totalBytesWritten:expectedTotalBytes:"),
    ("NSURLConnectionDownloadDelegate", "connectionDidFinishDownloading:destinationURL:"),
    ("NSURLConnectionDownloadDelegate", "connectionDidResumeDownloading:totalBytesWritten:expectedTotalBytes:"),
    ("NSURLCredential", "initWithTrust:"),
    ("NSURLCredentialStorage", "getCredentialsForProtectionSpace:task:completionHandler:"),
    ("NSURLCredentialStorage", "getDefaultCredentialForProtectionSpace:task:completionHandler:"),
    ("NSURLCredentialStorage", "removeCredential:forProtectionSpace:options:task:"),
    ("NSURLCredentialStorage", "setCredential:forProtectionSpace:task:"),
    ("NSURLCredentialStorage", "setDefaultCredential:forProtectionSpace:task:"),
    ("NSURLDownload", "canResumeDownloadDecodedWithEncodingMIMEType:"),
    ("NSURLDownload", "cancel"),
    ("NSURLDownload", "deletesFileUponFailure"),
    ("NSURLDownload", "initWithRequest:delegate:"),
    ("NSURLDownload", "initWithResumeData:delegate:path:"),
    ("NSURLDownload", "request"),
    ("NSURLDownload", "resumeData"),
    ("NSURLDownload", "setDestination:allowOverwrite:"),
    ("NSURLDownloadDelegate", "download:canAuthenticateAgainstProtectionSpace:"),
    ("NSURLDownloadDelegate", "download:decideDestinationWithSuggestedFilename:"),
    ("NSURLDownloadDelegate", "download:didCancel:"),
    ("NSURLDownloadDelegate", "download:didCreateDestination:"),
    ("NSURLDownloadDelegate", "download:didFailWithError:"),
    ("NSURLDownloadDelegate", "download:didReceive:"),
    ("NSURLDownloadDelegate", "download:didReceiveDataOfLength:"),
    ("NSURLDownloadDelegate", "download:shouldDecodeSourceDataOfMIMEType:"),
    ("NSURLDownloadDelegate", "download:willResumeWith:fromByte:"),
    ("NSURLDownloadDelegate", "download:willSend:redirectResponse:"),
    ("NSURLDownloadDelegate", "downloadDidBegin:"),
    ("NSURLDownloadDelegate", "downloadDidFinish:"),
    ("NSURLDownloadDelegate", "downloadShouldUseCredentialStorage:"),
    ("NSURLHandle", "addClient:"),
    ("NSURLHandle", "availableResourceData"),
    ("NSURLHandle", "backgroundLoadDidFailWithReason:"),
    ("NSURLHandle", "beginLoadInBackground"),
    ("NSURLHandle", "cachedHandleForURL:"),
    ("NSURLHandle", "canInitWithURL:"),
    ("NSURLHandle", "cancelLoadInBackground"),
    ("NSURLHandle", "didLoadBytes:loadComplete:"),
    ("NSURLHandle", "endLoadInBackground"),
    ("NSURLHandle", "expectedResourceDataSize"),
    ("NSURLHandle", "failureReason"),
    ("NSURLHandle", "flushCachedData"),
    ("NSURLHandle", "initWithURL:cached:"),
    ("NSURLHandle", "loadInBackground"),
    ("NSURLHandle", "loadInForeground"),
    ("NSURLHandle", "propertyForKey:"),
    ("NSURLHandle", "propertyForKeyIfAvailable:"),
    ("NSURLHandle", "registerURLHandleClass:"),
    ("NSURLHandle", "removeClient:"),
    ("NSURLHandle", "resourceData"),
    ("NSURLHandle", "writeData:"),
    ("NSURLHandle", "writeProperty:forKey:"),
    ("NSURLProtocol", "canInitWithTask:"),
    ("NSURLProtocol", "initWithTask:cachedResponse:client:"),
    ("NSURLProtocol", "task"),
    ("NSURLProtocolClient", "URLProtocol:cachedResponseIsValid:"),
    ("NSURLProtocolClient", "URLProtocol:didCancelAuthenticationChallenge:"),
    ("NSURLProtocolClient", "URLProtocol:didFailWithError:"),
    ("NSURLProtocolClient", "URLProtocol:didLoadData:"),
    ("NSURLProtocolClient", "URLProtocol:didReceiveAuthenticationChallenge:"),
    ("NSURLProtocolClient", "URLProtocol:didReceiveResponse:cacheStoragePolicy:"),
    ("NSURLProtocolClient", "URLProtocol:wasRedirectedToRequest:redirectResponse:"),
    ("NSURLProtocolClient", "URLProtocolDidFinishLoading:"),
    ("NSURLRequest", "allowsPersistentDNS"),
    ("NSURLRequest", "allowsUltraConstrainedNetworkAccess"),
    ("NSURLRequest", "cookiePartitionIdentifier"),
    ("NSURLRequest", "httpBody"),
    ("NSURLRequest", "httpBodyStream"),
    ("NSURLRequest", "httpMethod"),
    ("NSURLRequest", "httpShouldHandleCookies"),
    ("NSURLRequest", "httpShouldUsePipelining"),
    ("NSURLRequest", "initWithUrl:"),
    ("NSURLRequest", "initWithUrl:cachePolicy:timeoutInterval:"),
    ("NSURLRequest", "reloadIgnoringLocalCacheData"),
    ("NSURLRequest", "requiresDNSSECValidation"),
    ("NSURLRequest", "returnCacheDataDontLoad"),
    ("NSURLRequest", "returnCacheDataElseLoad"),
    ("NSURLRequest", "supportsSecureCoding"),
    ("NSURLRequest", "url"),
    ("NSURLRequest", "useProtocolCachePolicy"),
    ("NSURLSession", "streamTaskWithNetService:"),
    ("NSURLSessionConfiguration", "HTTPShouldUsePipelining"),
    ("NSURLSessionConfiguration", "TLSMaximumSupportedProtocol"),
    ("NSURLSessionConfiguration", "TLSMinimumSupportedProtocol"),
    ("NSURLSessionConfiguration", "allowsConstrainedNetworkAccess"),
    ("NSURLSessionConfiguration", "allowsExpensiveNetworkAccess"),
    ("NSURLSessionConfiguration", "backgroundSessionConfiguration:"),
    ("NSURLSessionConfiguration", "requiresDNSSECValidation"),
    ("NSURLSessionConfiguration", "setAllowsConstrainedNetworkAccess:"),
    ("NSURLSessionConfiguration", "setAllowsExpensiveNetworkAccess:"),
    ("NSURLSessionConfiguration", "setHTTPShouldUsePipelining:"),
    ("NSURLSessionConfiguration", "setRequiresDNSSECValidation:"),
    ("NSURLSessionConfiguration", "setTLSMaximumSupportedProtocol:"),
    ("NSURLSessionConfiguration", "setTLSMinimumSupportedProtocol:"),
    ("NSURLSessionDataDelegate", "URLSession:dataTask:didBecomeDownloadTask:"),
    ("NSURLSessionDataDelegate", "URLSession:dataTask:didBecomeStreamTask:"),
    ("NSURLSessionDataDelegate", "URLSession:dataTask:didReceiveData:"),
    ("NSURLSessionDataDelegate", "URLSession:dataTask:didReceiveResponse:completionHandler:"),
    ("NSURLSessionDataDelegate", "URLSession:dataTask:willCacheResponse:completionHandler:"),
    ("NSURLSessionDelegate", "URLSession:didBecomeInvalidWithError:"),
    ("NSURLSessionDelegate", "URLSession:didReceiveChallenge:completionHandler:"),
    ("NSURLSessionDelegate", "URLSessionDidFinishEventsForBackgroundURLSession:"),
    ("NSURLSessionDownloadDelegate", "URLSession:downloadTask:didFinishDownloadingToURL:"),
    ("NSURLSessionDownloadDelegate", "URLSession:downloadTask:didResumeAtOffset:expectedTotalBytes:"),
    ("NSURLSessionDownloadDelegate", "URLSession:downloadTask:didWriteData:totalBytesWritten:totalBytesExpectedToWrite:"),
    ("NSURLSessionStreamDelegate", "URLSession:betterRouteDiscoveredForStreamTask:"),
    ("NSURLSessionStreamDelegate", "URLSession:readClosedForStreamTask:"),
    ("NSURLSessionStreamDelegate", "URLSession:streamTask:didBecomeInputStream:outputStream:"),
    ("NSURLSessionStreamDelegate", "URLSession:writeClosedForStreamTask:"),
    ("NSURLSessionTask", "countOfBytesClientExpectsToReceive"),
    ("NSURLSessionTask", "countOfBytesClientExpectsToSend"),
    ("NSURLSessionTask", "prefersIncrementalDelivery"),
    ("NSURLSessionTask", "setCountOfBytesClientExpectsToReceive:"),
    ("NSURLSessionTask", "setCountOfBytesClientExpectsToSend:"),
    ("NSURLSessionTask", "setPrefersIncrementalDelivery:"),
    ("NSURLSessionTaskDelegate", "URLSession:didCreateTask:"),
    ("NSURLSessionTaskDelegate", "URLSession:task:didCompleteWithError:"),
    ("NSURLSessionTaskDelegate", "URLSession:task:didFinishCollectingMetrics:"),
    ("NSURLSessionTaskDelegate", "URLSession:task:didReceiveChallenge:completionHandler:"),
    ("NSURLSessionTaskDelegate", "URLSession:task:didSendBodyData:totalBytesSent:totalBytesExpectedToSend:"),
    ("NSURLSessionTaskDelegate", "URLSession:task:needNewBodyStream:"),
    ("NSURLSessionTaskDelegate", "URLSession:task:willBeginDelayedRequest:completionHandler:"),
    ("NSURLSessionTaskDelegate", "URLSession:task:willPerformHTTPRedirection:newRequest:completionHandler:"),
    ("NSURLSessionTaskDelegate", "URLSession:taskIsWaitingForConnectivity:"),
    ("NSURLSessionTaskTransactionMetrics", "cellular"),
    ("NSURLSessionTaskTransactionMetrics", "constrained"),
    ("NSURLSessionTaskTransactionMetrics", "countOfRequestBodyBytesBeforeEncoding"),
    ("NSURLSessionTaskTransactionMetrics", "countOfRequestBodyBytesSent"),
    ("NSURLSessionTaskTransactionMetrics", "countOfRequestHeaderBytesSent"),
    ("NSURLSessionTaskTransactionMetrics", "countOfResponseBodyBytesAfterDecoding"),
    ("NSURLSessionTaskTransactionMetrics", "countOfResponseBodyBytesReceived"),
    ("NSURLSessionTaskTransactionMetrics", "countOfResponseHeaderBytesReceived"),
    ("NSURLSessionTaskTransactionMetrics", "domainResolutionProtocol"),
    ("NSURLSessionTaskTransactionMetrics", "expensive"),
    ("NSURLSessionTaskTransactionMetrics", "localAddress"),
    ("NSURLSessionTaskTransactionMetrics", "localPort"),
    ("NSURLSessionTaskTransactionMetrics", "multipath"),
    ("NSURLSessionTaskTransactionMetrics", "negotiatedTLSCipherSuite"),
    ("NSURLSessionTaskTransactionMetrics", "negotiatedTLSProtocolVersion"),
    ("NSURLSessionTaskTransactionMetrics", "proxyConnection"),
    ("NSURLSessionTaskTransactionMetrics", "remoteAddress"),
    ("NSURLSessionTaskTransactionMetrics", "remotePort"),
    ("NSURLSessionTaskTransactionMetrics", "reusedConnection"),
    ("NSURLSessionWebSocketDelegate", "URLSession:webSocketTask:didCloseWithCode:reason:"),
    ("NSURLSessionWebSocketDelegate", "URLSession:webSocketTask:didOpenWithProtocol:"),
    ("NSURLSessionWebSocketTask", "sendPingWithPongReceiveHandler:"),
    ("NSUUID", "compare:"),
    ("NSUUID", "getBytes:"),
    ("NSUUID", "initWithUuidBytes:"),
    ("NSUUID", "initWithUuidString:"),
    ("NSUUID", "uuidString"),
    ("NSUbiquitousKeyValueStore", "arrayForKey:"),
    ("NSUbiquitousKeyValueStore", "boolForKey:"),
    ("NSUbiquitousKeyValueStore", "dataForKey:"),
    ("NSUbiquitousKeyValueStore", "default"),
    ("NSUbiquitousKeyValueStore", "defaultStore"),
    ("NSUbiquitousKeyValueStore", "dictionaryForKey:"),
    ("NSUbiquitousKeyValueStore", "dictionaryRepresentation"),
    ("NSUbiquitousKeyValueStore", "didChangeExternallyNotification"),
    ("NSUbiquitousKeyValueStore", "doubleForKey:"),
    ("NSUbiquitousKeyValueStore", "longLongForKey:"),
    ("NSUbiquitousKeyValueStore", "objectForKey:"),
    ("NSUbiquitousKeyValueStore", "removeObjectForKey:"),
    ("NSUbiquitousKeyValueStore", "set:forKey:"),
    ("NSUbiquitousKeyValueStore", "setArray:forKey:"),
    ("NSUbiquitousKeyValueStore", "setBool:forKey:"),
    ("NSUbiquitousKeyValueStore", "setData:forKey:"),
    ("NSUbiquitousKeyValueStore", "setDictionary:forKey:"),
    ("NSUbiquitousKeyValueStore", "setDouble:forKey:"),
    ("NSUbiquitousKeyValueStore", "setLongLong:forKey:"),
    ("NSUbiquitousKeyValueStore", "setObject:forKey:"),
    ("NSUbiquitousKeyValueStore", "setString:forKey:"),
    ("NSUbiquitousKeyValueStore", "stringForKey:"),
    ("NSUbiquitousKeyValueStore", "synchronize"),
    ("NSUnarchiver", "allUnarchivedObjects"),
    ("NSUnarchiver", "classNameDecodedForArchiveClassName:"),
    ("NSUnarchiver", "classVersions"),
    ("NSUnarchiver", "cursor"),
    ("NSUnarchiver", "datax"),
    ("NSUnarchiver", "decodeClassName:asClassName:"),
    ("NSUnarchiver", "initWithForReadingWith:"),
    ("NSUnarchiver", "initWithForReadingWithData:"),
    ("NSUnarchiver", "lastLabel"),
    ("NSUnarchiver", "map"),
    ("NSUnarchiver", "pointerTable"),
    ("NSUnarchiver", "replace:with:"),
    ("NSUnarchiver", "reserved"),
    ("NSUnarchiver", "streamerVersion"),
    ("NSUnarchiver", "stringTable"),
    ("NSUnarchiver", "swap"),
    ("NSUnarchiver", "systemVersion"),
    ("NSUnarchiver", "unarchiveObjectWith:"),
    ("NSUnarchiver", "unused1"),
    ("NSUnarchiver", "unused2"),
    ("NSUndoManager", "redoActionIsDiscardable"),
    ("NSUndoManager", "redoing"),
    ("NSUndoManager", "registerUndoWithTarget:handler:"),
    ("NSUndoManager", "setActionIsDiscardable:"),
    ("NSUndoManager", "undoActionIsDiscardable"),
    ("NSUndoManager", "undoRegistrationEnabled"),
    ("NSUndoManager", "undoing"),
    ("NSUniqueIDSpecifier", "initWithCoder:"),
    ("NSUniqueIDSpecifier", "initWithContainerClassDescription:containerSpecifier:key:uniqueID:"),
    ("NSUniqueIDSpecifier", "uniqueID"),
    ("NSUnitAcceleration", "gravity"),
    ("NSUnitAcceleration", "metersPerSecondSquared"),
    ("NSUnitConverterLinear", "coefficient"),
    ("NSUnitConverterLinear", "constant"),
    ("NSUnitConverterLinear", "initWithCoefficient:"),
    ("NSUnitMass", "poundsMass"),
    ("NSUserActivity", "addUserInfoEntriesFrom:"),
    ("NSUserActivity", "appClipActivationPayload"),
    ("NSUserActivity", "appEntityIdentifier"),
    ("NSUserActivity", "contentAttributeSet"),
    ("NSUserActivity", "contextIdentifierPath"),
    ("NSUserActivity", "deleteAllSavedUserActivitiesCompletionHandler:"),
    ("NSUserActivity", "deleteAllSavedUserActivitiesWithCompletionHandler:"),
    ("NSUserActivity", "deleteSavedUserActivitiesWithPersistentIdentifiers:completionHandler:"),
    ("NSUserActivity", "detectedBarcodeDescriptor"),
    ("NSUserActivity", "eligibleForHandoff"),
    ("NSUserActivity", "eligibleForPrediction"),
    ("NSUserActivity", "eligibleForPublicIndexing"),
    ("NSUserActivity", "eligibleForSearch"),
    ("NSUserActivity", "externalMediaContentIdentifier"),
    ("NSUserActivity", "getContinuationStreamsCompletionHandler:"),
    ("NSUserActivity", "getContinuationStreamsWithCompletionHandler:"),
    ("NSUserActivity", "interaction"),
    ("NSUserActivity", "isClassKitDeepLink"),
    ("NSUserActivity", "mapItem"),
    ("NSUserActivity", "ndefMessagePayload"),
    ("NSUserActivity", "setSupportsContinuationStreams:"),
    ("NSUserActivity", "setTypedPayload:"),
    ("NSUserActivity", "shortcutAvailability"),
    ("NSUserActivity", "supportsContinuationStreams"),
    ("NSUserActivity", "typedPayload:"),
    ("NSUserActivity", "widgetConfigurationIntentOf:"),
    ("NSUserActivityDelegate", "userActivity:didReceive:outputStream:"),
    ("NSUserActivityDelegate", "userActivity:didReceiveInputStream:outputStream:"),
    ("NSUserActivityDelegate", "userActivityWasContinued:"),
    ("NSUserActivityDelegate", "userActivityWillSave:"),
    ("NSUserAppleScriptTask", "executeWithAppleEvent:completionHandler:"),
    ("NSUserAutomatorTask", "executeWithInput:completionHandler:"),
    ("NSUserAutomatorTask", "variables"),
    ("NSUserDefaults", "initWithUser:"),
    ("NSUserNotification", "actionButtonTitle"),
    ("NSUserNotification", "activationType"),
    ("NSUserNotification", "actualDeliveryDate"),
    ("NSUserNotification", "additionalActions"),
    ("NSUserNotification", "additionalActivationAction"),
    ("NSUserNotification", "contentImage"),
    ("NSUserNotification", "deliveryDate"),
    ("NSUserNotification", "deliveryRepeatInterval"),
    ("NSUserNotification", "deliveryTimeZone"),
    ("NSUserNotification", "hasActionButton"),
    ("NSUserNotification", "hasReplyButton"),
    ("NSUserNotification", "identifier"),
    ("NSUserNotification", "informativeText"),
    ("NSUserNotification", "isPresented"),
    ("NSUserNotification", "isRemote"),
    ("NSUserNotification", "otherButtonTitle"),
    ("NSUserNotification", "response"),
    ("NSUserNotification", "responsePlaceholder"),
    ("NSUserNotification", "soundName"),
    ("NSUserNotification", "subtitle"),
    ("NSUserNotification", "title"),
    ("NSUserNotification", "userInfo"),
    ("NSUserNotificationAction", "identifier"),
    ("NSUserNotificationAction", "initWithIdentifier:title:"),
    ("NSUserNotificationAction", "title"),
    ("NSUserNotificationCenter", "default"),
    ("NSUserNotificationCenter", "delegate"),
    ("NSUserNotificationCenter", "deliver:"),
    ("NSUserNotificationCenter", "deliveredNotifications"),
    ("NSUserNotificationCenter", "removeAllDeliveredNotifications"),
    ("NSUserNotificationCenter", "removeDeliveredNotification:"),
    ("NSUserNotificationCenter", "removeScheduledNotification:"),
    ("NSUserNotificationCenter", "scheduleNotification:"),
    ("NSUserNotificationCenter", "scheduledNotifications"),
    ("NSUserNotificationCenterDelegate", "userNotificationCenter:didActivate:"),
    ("NSUserNotificationCenterDelegate", "userNotificationCenter:didDeliver:"),
    ("NSUserNotificationCenterDelegate", "userNotificationCenter:shouldPresent:"),
    ("NSUserScriptTask", "executeCompletionHandler:"),
    ("NSUserScriptTask", "initWithURL:"),
    ("NSUserScriptTask", "initWithUrl:"),
    ("NSUserScriptTask", "scriptURL"),
    ("NSUserUnixTask", "executeWithArguments:completionHandler:"),
    ("NSUserUnixTask", "standardError"),
    ("NSUserUnixTask", "standardInput"),
    ("NSUserUnixTask", "standardOutput"),
    ("NSValue", "caTransform3DValue"),
    ("NSValue", "cgAffineTransformValue"),
    ("NSValue", "cgPointValue"),
    ("NSValue", "cgRectValue"),
    ("NSValue", "cgSizeValue"),
    ("NSValue", "cgVectorValue"),
    ("NSValue", "directionalEdgeInsetsValue"),
    ("NSValue", "gcPoint2Value"),
    ("NSValue", "initWithCATransform3D:"),
    ("NSValue", "initWithCGAffineTransform:"),
    ("NSValue", "initWithCGPoint:"),
    ("NSValue", "initWithCGRect:"),
    ("NSValue", "initWithCGSize:"),
    ("NSValue", "initWithCGVector:"),
    ("NSValue", "initWithCMTime:"),
    ("NSValue", "initWithCMTimeMapping:"),
    ("NSValue", "initWithCMTimeRange:"),
    ("NSValue", "initWithCMVideoDimensions:"),
    ("NSValue", "initWithDirectionalEdgeInsets:"),
    ("NSValue", "initWithEdgeInsets:"),
    ("NSValue", "initWithGCPoint2:"),
    ("NSValue", "initWithMKCoordinate:"),
    ("NSValue", "initWithMKCoordinateSpan:"),
    ("NSValue", "initWithNonretainedObject:"),
    ("NSValue", "initWithPoint:"),
    ("NSValue", "initWithPointer:"),
    ("NSValue", "initWithRange:"),
    ("NSValue", "initWithRect:"),
    ("NSValue", "initWithSCNMatrix4:"),
    ("NSValue", "initWithSCNVector3:"),
    ("NSValue", "initWithSCNVector4:"),
    ("NSValue", "initWithSize:"),
    ("NSValue", "initWithUIEdgeInsets:"),
    ("NSValue", "initWithUIOffset:"),
    ("NSValue", "isEqualTo:"),
    ("NSValue", "mkCoordinateSpanValue"),
    ("NSValue", "mkCoordinateValue"),
    ("NSValue", "scnMatrix4Value"),
    ("NSValue", "scnVector3Value"),
    ("NSValue", "scnVector4Value"),
    ("NSValue", "timeMappingValue"),
    ("NSValue", "timeRangeValue"),
    ("NSValue", "timeValue"),
    ("NSValue", "uiEdgeInsetsValue"),
    ("NSValue", "uiOffsetValue"),
    ("NSValue", "value:withObjCType:"),
    ("NSValue", "valueOf:"),
    ("NSValue", "videoDimensionsValue"),
    ("NSValueTransformerName", "initWithRawValue:"),
    ("NSValueTransformerName", "isNilTransformerName"),
    ("NSValueTransformerName", "isNotNilTransformerName"),
    ("NSValueTransformerName", "keyedUnarchiveFromDataTransformerName"),
    ("NSValueTransformerName", "negateBooleanTransformerName"),
    ("NSValueTransformerName", "secureUnarchiveFromDataTransformerName"),
    ("NSValueTransformerName", "unarchiveFromDataTransformerName"),
    ("NSWhoseSpecifier", "endSubelementIdentifier"),
    ("NSWhoseSpecifier", "endSubelementIndex"),
    ("NSWhoseSpecifier", "initWithCoder:"),
    ("NSWhoseSpecifier", "initWithContainerClassDescription:containerSpecifier:key:test:"),
    ("NSWhoseSpecifier", "startSubelementIdentifier"),
    ("NSWhoseSpecifier", "startSubelementIndex"),
    ("NSWhoseSpecifier", "test"),
    ("NSXMLParser", "allowedExternalEntityURLs"),
    ("NSXMLParser", "externalEntityResolvingPolicy"),
    ("NSXMLParser", "setAllowedExternalEntityURLs:"),
    ("NSXMLParser", "setExternalEntityResolvingPolicy:"),
    ("NSXMLParserDelegate", "parser:didEndElement:namespaceURI:qualifiedName:"),
    ("NSXMLParserDelegate", "parser:didEndMappingPrefix:"),
    ("NSXMLParserDelegate", "parser:didStartElement:namespaceURI:qualifiedName:attributes:"),
    ("NSXMLParserDelegate", "parser:didStartMappingPrefix:toURI:"),
    ("NSXMLParserDelegate", "parser:foundAttributeDeclarationWithName:forElement:type:defaultValue:"),
    ("NSXMLParserDelegate", "parser:foundCDATA:"),
    ("NSXMLParserDelegate", "parser:foundCharacters:"),
    ("NSXMLParserDelegate", "parser:foundComment:"),
    ("NSXMLParserDelegate", "parser:foundElementDeclarationWithName:model:"),
    ("NSXMLParserDelegate", "parser:foundExternalEntityDeclarationWithName:publicID:systemID:"),
    ("NSXMLParserDelegate", "parser:foundIgnorableWhitespace:"),
    ("NSXMLParserDelegate", "parser:foundInternalEntityDeclarationWithName:value:"),
    ("NSXMLParserDelegate", "parser:foundNotationDeclarationWithName:publicID:systemID:"),
    ("NSXMLParserDelegate", "parser:foundProcessingInstructionWithTarget:data:"),
    ("NSXMLParserDelegate", "parser:foundUnparsedEntityDeclarationWithName:publicID:systemID:notationName:"),
    ("NSXMLParserDelegate", "parser:parseErrorOccurred:"),
    ("NSXMLParserDelegate", "parser:resolveExternalEntityName:systemID:"),
    ("NSXMLParserDelegate", "parser:validationErrorOccurred:"),
    ("NSXMLParserDelegate", "parserDidEndDocument:"),
    ("NSXMLParserDelegate", "parserDidStartDocument:"),
    ("NSXPCCoder", "connection"),
    ("NSXPCCoder", "decodeXPCObjectOfType:forKey:"),
    ("NSXPCCoder", "encodeXPCObject:forKey:"),
    ("NSXPCCoder", "setUserInfo:"),
    ("NSXPCCoder", "userInfo"),
    ("NSXPCConnection", "activate"),
    ("NSXPCConnection", "auditSessionIdentifier"),
    ("NSXPCConnection", "current"),
    ("NSXPCConnection", "currentConnection"),
    ("NSXPCConnection", "effectiveGroupIdentifier"),
    ("NSXPCConnection", "effectiveUserIdentifier"),
    ("NSXPCConnection", "endpoint"),
    ("NSXPCConnection", "exportedInterface"),
    ("NSXPCConnection", "exportedObject"),
    ("NSXPCConnection", "initWithListenerEndpoint:"),
    ("NSXPCConnection", "initWithMachServiceName:options:"),
    ("NSXPCConnection", "initWithServiceName:"),
    ("NSXPCConnection", "interruptionHandler"),
    ("NSXPCConnection", "invalidate"),
    ("NSXPCConnection", "invalidationHandler"),
    ("NSXPCConnection", "processIdentifier"),
    ("NSXPCConnection", "remoteObjectInterface"),
    ("NSXPCConnection", "remoteObjectProxy"),
    ("NSXPCConnection", "remoteObjectProxyWithErrorHandler:"),
    ("NSXPCConnection", "resume"),
    ("NSXPCConnection", "scheduleSendBarrierBlock:"),
    ("NSXPCConnection", "serviceName"),
    ("NSXPCConnection", "setCodeSigningRequirement:"),
    ("NSXPCConnection", "setExportedInterface:"),
    ("NSXPCConnection", "setExportedObject:"),
    ("NSXPCConnection", "setRemoteObjectInterface:"),
    ("NSXPCConnection", "setVoid:"),
    ("NSXPCConnection", "suspend"),
    ("NSXPCConnection", "synchronousRemoteObjectProxyWithErrorHandler:"),
    ("NSXPCConnection", "void"),
    ("NSXPCInterface", "XPCTypeForSelector:argumentIndex:ofReply:"),
    ("NSXPCInterface", "classesFor:argumentIndex:ofReply:"),
    ("NSXPCInterface", "classesForSelector:argumentIndex:ofReply:"),
    ("NSXPCInterface", "forSelector:argumentIndex:ofReply:"),
    ("NSXPCInterface", "initWithWith:"),
    ("NSXPCInterface", "initWithWithProtocol:"),
    ("NSXPCInterface", "interfaceForSelector:argumentIndex:ofReply:"),
    ("NSXPCInterface", "interfaceWithProtocol:"),
    ("NSXPCInterface", "protocol"),
    ("NSXPCInterface", "setClasses:for:argumentIndex:ofReply:"),
    ("NSXPCInterface", "setClasses:forSelector:argumentIndex:ofReply:"),
    ("NSXPCInterface", "setInterface:for:argumentIndex:ofReply:"),
    ("NSXPCInterface", "setInterface:forSelector:argumentIndex:ofReply:"),
    ("NSXPCInterface", "setProtocol:"),
    ("NSXPCInterface", "setXPCType:for:argumentIndex:ofReply:"),
    ("NSXPCInterface", "setXPCType:forSelector:argumentIndex:ofReply:"),
    ("NSXPCInterface", "xpcTypeFor:argumentIndex:ofReply:"),
    ("NSXPCListener", "activate"),
    ("NSXPCListener", "anonymous"),
    ("NSXPCListener", "anonymousListener"),
    ("NSXPCListener", "delegate"),
    ("NSXPCListener", "endpoint"),
    ("NSXPCListener", "initWithMachServiceName:"),
    ("NSXPCListener", "invalidate"),
    ("NSXPCListener", "resume"),
    ("NSXPCListener", "service"),
    ("NSXPCListener", "serviceListener"),
    ("NSXPCListener", "setConnectionCodeSigningRequirement:"),
    ("NSXPCListener", "setDelegate:"),
    ("NSXPCListener", "suspend"),
    ("NSXPCListenerDelegate", "listener:shouldAcceptNewConnection:"),
    ("NSXPCProxyCreating", "remoteObjectProxy"),
    ("NSXPCProxyCreating", "remoteObjectProxyWithErrorHandler:"),
    ("NSXPCProxyCreating", "synchronousRemoteObjectProxyWithErrorHandler:"),
];

/// True when this batch wires (class, selector).
pub fn batch_contains(class: &str, selector: &str) -> bool {
    BATCH.binary_search(&(class, selector)).is_ok()
}

/// True when the batch routes this class at all.
pub fn batch_class(class: &str) -> bool {
    BATCH
        .binary_search_by(|(owner, _)| (*owner).cmp(class))
        .is_ok()
}

/// A fresh instance object for a batch-only class.
pub fn batch_object(class: &str) -> Option<FoundationObject> {
    batch_class(class).then(|| FoundationObject::External {
        addr: 0,
        class: class.to_string(),
    })
}

/// Return-type character inferred from the selector name,
/// for the registered method signature.
fn return_char(selector: &str) -> char {
    if is_predicate(selector) {
        'c'
    } else if is_count(selector) {
        'q'
    } else if is_void(selector) {
        'v'
    } else if selector.contains("Value") || selector.ends_with("Interval") {
        'd'
    } else {
        '@'
    }
}

fn method_types(selector: &str) -> String {
    let mut types = format!("{}@:", return_char(selector));
    for _ in 0..selector.matches(':').count() {
        types.push('@');
    }
    types
}

/// Merge the batch methods into the wave1 class list: existing
/// classes gain the missing selectors, batch-only classes are
/// appended as new routed classes.
pub fn merge_batch_classes(mut classes: Vec<ObjCClass>) -> Vec<ObjCClass> {
    let mut known: HashSet<String> = classes.iter().map(|c| c.name.clone()).collect();
    for (class, selector) in BATCH {
        if let Some(entry) = classes.iter_mut().find(|c| c.name == *class) {
            if !entry.methods.iter().any(|m| m.name == *selector) {
                entry
                    .methods
                    .push(method(class, selector, &method_types(selector)));
            }
        } else if known.insert(class.to_string()) {
            classes.push(class_entry(
                class,
                vec![method(class, selector, &method_types(selector))],
            ));
        } else if let Some(entry) = classes.iter_mut().find(|c| c.name == *class) {
            entry
                .methods
                .push(method(class, selector, &method_types(selector)));
        }
    }
    classes
}

fn is_predicate(selector: &str) -> bool {
    [
        "is", "has", "can", "should", "allows", "supports", "contains",
    ]
    .iter()
    .any(|prefix| {
        selector.starts_with(prefix)
            && selector[prefix.len()..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_uppercase() || c == ':')
    }) || selector.starts_with("isEqual")
}

fn is_count(selector: &str) -> bool {
    matches!(
        selector,
        "count"
            | "length"
            | "version"
            | "index"
            | "location"
            | "capacity"
            | "hash"
            | "cStringLength"
    ) || selector.ends_with("Count")
        || selector.ends_with("Length")
        || selector.ends_with("Index")
        || selector.starts_with("numberOf")
}

fn is_void(selector: &str) -> bool {
    selector.starts_with("set") && selector.ends_with(':') && selector.matches(':').count() == 1
        || [
            "add",
            "remove",
            "insert",
            "append",
            "delete",
            "clear",
            "reset",
            "cancel",
            "invalidate",
            "start",
            "stop",
            "pause",
            "resume",
            "close",
            "open",
            "flush",
            "synchronize",
            "register",
            "unregister",
            "encode",
            "write",
            "save",
            "load",
            "perform",
            "post",
            "send",
            "notify",
            "update",
            "refresh",
            "reload",
            "sort",
            "shuffle",
            "reverse",
            "finalize",
            "dealloc",
            "awake",
            "prepare",
            "begin",
            "end",
            "commit",
            "rollback",
            "lock",
            "unlock",
            "signal",
            "broadcast",
            "wait",
            "run",
            "schedule",
            "unschedule",
            "activate",
            "deactivate",
            "enable",
            "disable",
        ]
        .iter()
        .any(|prefix| {
            selector.starts_with(prefix)
                && selector[prefix.len()..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_uppercase() || c == ':')
        })
}

/// Property name for a one-argument `setX:` setter.
fn setter_property(selector: &str) -> Option<String> {
    let rest = selector.strip_prefix("set")?.strip_suffix(':')?;
    if rest.contains(':') || rest.is_empty() {
        return None;
    }
    let mut chars = rest.chars();
    let first = chars.next()?.to_ascii_lowercase();
    Some(format!("{first}{}", chars.as_str()))
}

type FResult = Result<FoundationValue, FoundationError>;

impl FoundationRuntime {
    /// Batch instance dispatch. `None` when the pair is not
    /// in the batch, so the caller falls through to wave1.
    pub(crate) fn selectors_foundation_send(
        &mut self,
        class: &str,
        selector: &str,
        receiver: ObjectId,
        args: &[FoundationValue],
    ) -> Option<FResult> {
        // NSCharacterSet, NSByteCountFormatter and
        // NSDateInterval have real
        // wave1 implementations,
        // including its Swift-name aliases; the batch stub
        // must not shadow it (initWithContentsOfFile: on a
        // missing file is nil, not the receiver).
        if matches!(
            class,
            "NSCharacterSet"
            | "NSMutableCharacterSet"
            | "NSISO8601DateFormatter"
            | "NSByteCountFormatter"
            | "NSDateInterval"
            | "NSRelativeDateTimeFormatter"
            | "NSDateComponentsFormatter"
            | "NSListFormatter"
            | "NSPersonNameComponentsFormatter"
            | "NSEnergyFormatter"
            | "NSMassFormatter"
            | "NSLengthFormatter"
            | "NSUndoManager"
            | "NSProgress"
            | "NSOperation"
            | "NSBlockOperation"
            | "NSInvocationOperation"
            | "NSOperationQueue"
            | "NSAffineTransform"
            | "NSValueTransformer"
            | "NSLock"
            | "NSRecursiveLock"
            | "NSCondition"
            | "NSConditionLock"
            | "NSHashTable"
            | "NSMapTable"
            | "NSPointerArray"
            | "NSPipe"
            | "NSFileHandle"
            | "NSDataDetector"
            | "NSOrthography"
            | "NSLinguisticTagger"
            | "NSXMLParser"
            | "NSFileWrapper"
            | "NSStream"
            | "NSInputStream"
            | "NSOutputStream"
            | "NSHTTPCookie"
            | "NSHTTPCookieStorage"
            | "NSHost"
            | "NSNetService"
            | "NSNetServiceBrowser"
            | "NSUbiquitousKeyValueStore"
            | "NSFileCoordinator"
            | "NSFileAccessIntent"
            | "NSItemProvider"
            | "NSFilePromiseProvider"
            | "NSFileProviderDomain"
            | "NSFileProviderManager"
            | "NSFileProviderService"
            | "NSMetadataItem"
            | "NSMetadataQueryResultGroup"
            | "NSMetadataQueryAttributeValueTuple"
            | "NSMetadataQuery"
            | "NSNotificationQueue"
            | "NSExtensionItem"
            | "NSBackgroundActivityScheduler"
            | "NSAttributedStringMarkdownSourcePosition"
            | "NSDecimalNumberHandler"
            | "NSException"
            | "NSAssertionHandler"
            | "NSProcessInfo"
            | "NSURLResponse"
            | "NSHTTPURLResponse"
            | "NSCachedURLResponse"
            | "NSURLCredential"
            | "NSURLProtectionSpace"
            | "NSURLAuthenticationChallenge"
            | "NSURLCredentialStorage"
            | "NSURLCache"
            | "NSURLSessionWebSocketMessage"
            | "NSURLSessionTaskMetrics"
            | "NSURLSessionTaskTransactionMetrics"
            | "NSURLSessionConfiguration"
            | "NSURLSessionTask"
            | "NSURLSession"
            | "NSURLProtocol"
            | "NSURLConnection"
            | "NSURLDownload"
            | "NSPort"
            | "NSBundleResourceRequest"
            | "NSFileVersion"
            | "NSMachPort"
            | "NSMessagePort"
            | "NSMachBootstrapServer"
            | "NSMessagePortNameServer"
            | "NSSocketPortNameServer"
            | "NSSocketPort"
            | "NSDistributedLock"
            | "NSPortCoder"
            | "NSDistantObject"
            | "NSConnection"
            | "NSProtocolChecker"
            | "NSDistantObjectRequest"
            | "NSAttributedStringMarkdownParsingOptions"
            | "NSClassDescription"
            | "NSScriptClassDescription"
            | "NSScriptCoercionHandler"
            | "NSScriptCommand"
            | "NSScriptCommandDescription"
            | "NSScriptExecutionContext"
            | "NSScriptObjectSpecifier"
            | "NSScriptSuiteRegistry"
            | "NSScriptWhoseTest"
            | "NSLogicalTest"
            | "NSSpecifierTest"
            | "NSIndexSpecifier"
            | "NSNameSpecifier"
            | "NSPropertySpecifier"
            | "NSRangeSpecifier"
            | "NSUniqueIDSpecifier"
            | "NSRelativeSpecifier"
            | "NSWhoseSpecifier"
            | "NSMiddleSpecifier"
            | "NSRandomSpecifier"
            | "NSPositionalSpecifier"
            | "NSAppleEventDescriptor"
            | "NSAppleEventManager"
            | "NSAppleScript"
            | "NSCalendarDate"
            | "NSExtensionContext"
            | "NSGarbageCollector"
            | "NSMorphology"
            | "NSMorphologyCustomPronoun"
            | "NSMorphologyPronoun"
            | "NSPresentationIntent"
            | "NSProxy"
            | "NSURLHandle"
            | "NSUserNotification"
            | "NSUserNotificationAction"
            | "NSUserNotificationCenter"
            | "NSXPCCoder"
            | "NSUserScriptTask"
            | "NSUserUnixTask"
            | "NSUserAppleScriptTask"
            | "NSUserAutomatorTask"
            | "NSSpellServer"
            | "NSInflectionRule"
            | "NSInflectionRuleExplicit"
            | "NSTermOfAddress"
            | "NSLocalizedNumberFormatRule"
            | "NSFileSecurity"
            | "NSKeyValueObservation"
            | "NSKeyValueSharedObserversSnapshot"
            | "NSPurgeableData"
            | "NSXPCListenerEndpoint"
            | "NSCountCommand"
            | "NSExistsCommand"
            | "NSGetCommand"
            | "NSCloneCommand"
            | "NSDeleteCommand"
            | "NSMoveCommand"
            | "NSSetCommand"
            | "NSCloseCommand"
            | "NSCreateCommand"
            | "NSQuitCommand"
        ) {
            return None;
        }
        if !batch_contains(class, selector) {
            return None;
        }
        Some(self.batch_send(class, selector, receiver, args))
    }

    /// Batch class dispatch, same contract as above.
    pub(crate) fn selectors_foundation_send_class(
        &mut self,
        class: &str,
        selector: &str,
        args: &[FoundationValue],
    ) -> Option<FResult> {
        if matches!(
            class,
            "NSCharacterSet"
            | "NSMutableCharacterSet"
            | "NSISO8601DateFormatter"
            | "NSByteCountFormatter"
            | "NSDateInterval"
            | "NSRelativeDateTimeFormatter"
            | "NSDateComponentsFormatter"
            | "NSListFormatter"
            | "NSPersonNameComponentsFormatter"
            | "NSEnergyFormatter"
            | "NSMassFormatter"
            | "NSLengthFormatter"
            | "NSUndoManager"
            | "NSProgress"
            | "NSOperation"
            | "NSBlockOperation"
            | "NSInvocationOperation"
            | "NSOperationQueue"
            | "NSAffineTransform"
            | "NSValueTransformer"
            | "NSLock"
            | "NSRecursiveLock"
            | "NSCondition"
            | "NSConditionLock"
            | "NSHashTable"
            | "NSMapTable"
            | "NSPointerArray"
            | "NSPipe"
            | "NSFileHandle"
            | "NSDataDetector"
            | "NSOrthography"
            | "NSLinguisticTagger"
            | "NSXMLParser"
            | "NSFileWrapper"
            | "NSStream"
            | "NSInputStream"
            | "NSOutputStream"
            | "NSHTTPCookie"
            | "NSHTTPCookieStorage"
            | "NSHost"
            | "NSNetService"
            | "NSNetServiceBrowser"
            | "NSUbiquitousKeyValueStore"
            | "NSFileCoordinator"
            | "NSFileAccessIntent"
            | "NSItemProvider"
            | "NSFilePromiseProvider"
            | "NSFileProviderDomain"
            | "NSFileProviderManager"
            | "NSFileProviderService"
            | "NSMetadataItem"
            | "NSMetadataQueryResultGroup"
            | "NSMetadataQueryAttributeValueTuple"
            | "NSMetadataQuery"
            | "NSNotificationQueue"
            | "NSExtensionItem"
            | "NSBackgroundActivityScheduler"
            | "NSAttributedStringMarkdownSourcePosition"
            | "NSDecimalNumberHandler"
            | "NSException"
            | "NSAssertionHandler"
            | "NSProcessInfo"
            | "NSURLResponse"
            | "NSHTTPURLResponse"
            | "NSCachedURLResponse"
            | "NSURLCredential"
            | "NSURLProtectionSpace"
            | "NSURLAuthenticationChallenge"
            | "NSURLCredentialStorage"
            | "NSURLCache"
            | "NSURLSessionWebSocketMessage"
            | "NSURLSessionTaskMetrics"
            | "NSURLSessionTaskTransactionMetrics"
            | "NSURLSessionConfiguration"
            | "NSURLSessionTask"
            | "NSURLSession"
            | "NSURLProtocol"
            | "NSURLConnection"
            | "NSURLDownload"
            | "NSPort"
            | "NSBundleResourceRequest"
            | "NSFileVersion"
            | "NSMachPort"
            | "NSMessagePort"
            | "NSMachBootstrapServer"
            | "NSMessagePortNameServer"
            | "NSSocketPortNameServer"
            | "NSSocketPort"
            | "NSDistributedLock"
            | "NSPortCoder"
            | "NSDistantObject"
            | "NSConnection"
            | "NSProtocolChecker"
            | "NSDistantObjectRequest"
            | "NSAttributedStringMarkdownParsingOptions"
            | "NSClassDescription"
            | "NSScriptClassDescription"
            | "NSScriptCoercionHandler"
            | "NSScriptCommand"
            | "NSScriptCommandDescription"
            | "NSScriptExecutionContext"
            | "NSScriptObjectSpecifier"
            | "NSScriptSuiteRegistry"
            | "NSScriptWhoseTest"
            | "NSLogicalTest"
            | "NSSpecifierTest"
            | "NSIndexSpecifier"
            | "NSNameSpecifier"
            | "NSPropertySpecifier"
            | "NSRangeSpecifier"
            | "NSUniqueIDSpecifier"
            | "NSRelativeSpecifier"
            | "NSWhoseSpecifier"
            | "NSMiddleSpecifier"
            | "NSRandomSpecifier"
            | "NSPositionalSpecifier"
            | "NSAppleEventDescriptor"
            | "NSAppleEventManager"
            | "NSAppleScript"
            | "NSCalendarDate"
            | "NSExtensionContext"
            | "NSGarbageCollector"
            | "NSMorphology"
            | "NSMorphologyCustomPronoun"
            | "NSMorphologyPronoun"
            | "NSPresentationIntent"
            | "NSProxy"
            | "NSURLHandle"
            | "NSUserNotification"
            | "NSUserNotificationAction"
            | "NSUserNotificationCenter"
            | "NSXPCCoder"
            | "NSUserScriptTask"
            | "NSUserUnixTask"
            | "NSUserAppleScriptTask"
            | "NSUserAutomatorTask"
            | "NSSpellServer"
            | "NSInflectionRule"
            | "NSInflectionRuleExplicit"
            | "NSTermOfAddress"
            | "NSLocalizedNumberFormatRule"
            | "NSFileSecurity"
            | "NSKeyValueObservation"
            | "NSKeyValueSharedObserversSnapshot"
            | "NSPurgeableData"
            | "NSXPCListenerEndpoint"
            | "NSCountCommand"
            | "NSExistsCommand"
            | "NSGetCommand"
            | "NSCloneCommand"
            | "NSDeleteCommand"
            | "NSMoveCommand"
            | "NSSetCommand"
            | "NSCloseCommand"
            | "NSCreateCommand"
            | "NSQuitCommand"
        ) {
            return None;
        }
        if !batch_contains(class, selector) {
            return None;
        }
        Some(self.batch_send_class(class, selector, args))
    }

    fn batch_send_class(
        &mut self,
        class: &str,
        selector: &str,
        args: &[FoundationValue],
    ) -> FResult {
        // Singleton-shaped factories answer one shared
        // instance per class; other object factories answer
        // a fresh instance. Scalar answers follow the same
        // typed defaults as instance dispatch.
        if is_predicate(selector) {
            return Ok(FoundationValue::Bool(false));
        }
        if is_count(selector) {
            return Ok(FoundationValue::Int(0));
        }
        if is_void(selector) {
            return Ok(FoundationValue::Void);
        }
        let _ = args;
        if selector.starts_with("shared")
            || selector.starts_with("default")
            || selector.starts_with("current")
            || selector.starts_with("standard")
            || selector.starts_with("main")
            || selector.starts_with("system")
            || selector.starts_with("autoupdating")
        {
            let key = format!("batch:{class}:{selector}");
            if let Some(id) = self.batch_singletons.get(&key) {
                return Ok(FoundationValue::Object(*id));
            }
            let id = self.alloc_batch_instance(class);
            self.batch_singletons.insert(key, id);
            return Ok(FoundationValue::Object(id));
        }
        Ok(FoundationValue::Object(self.alloc_batch_instance(class)))
    }

    fn alloc_batch_instance(&mut self, class: &str) -> ObjectId {
        match self.alloc_default(class) {
            Some(id) => id,
            None => self.alloc(FoundationObject::External {
                addr: 0,
                class: class.to_string(),
            }),
        }
    }

    fn batch_send(
        &mut self,
        class: &str,
        selector: &str,
        receiver: ObjectId,
        args: &[FoundationValue],
    ) -> FResult {
        // Tier 1: trivial real behavior on modelled state.
        if let Some(result) = self.batch_real(class, selector, receiver, args) {
            return result;
        }
        // Tier 2: property storage round-trip.
        if let Some(property) = setter_property(selector) {
            if let Some(value) = args.first() {
                self.batch_properties
                    .insert((receiver, property), value.clone());
            }
            return Ok(FoundationValue::Void);
        }
        if !selector.contains(':') {
            if let Some(value) = self.batch_properties.get(&(receiver, selector.to_string())) {
                return Ok(value.clone());
            }
        }
        // Tier 3: typed defaults.
        if selector == "init"
            || selector.starts_with("initWith")
            || selector.starts_with("init") && selector.contains(':')
        {
            return Ok(FoundationValue::Object(receiver));
        }
        if is_predicate(selector) {
            return Ok(FoundationValue::Bool(false));
        }
        if is_count(selector) {
            return Ok(FoundationValue::Int(0));
        }
        if is_void(selector) {
            return Ok(FoundationValue::Void);
        }
        if selector.contains("Value") || selector.ends_with("Interval") {
            return Ok(FoundationValue::Double(0.0));
        }
        if selector.ends_with("Range") || selector.starts_with("rangeOf") {
            return Ok(FoundationValue::Range {
                location: u64::MAX,
                length: 0,
            });
        }
        Ok(FoundationValue::Null)
    }

    fn batch_real(
        &mut self,
        class: &str,
        selector: &str,
        receiver: ObjectId,
        args: &[FoundationValue],
    ) -> Option<FResult> {
        let text = |rt: &Self, id: ObjectId| rt.nsstring_value(id).unwrap_or_default();
        let arg_text = |rt: &Self| -> String {
            match args.first() {
                Some(FoundationValue::Object(id)) => text(rt, *id),
                Some(FoundationValue::String(s)) => s.clone(),
                _ => String::new(),
            }
        };
        match (class, selector) {
            ("NSString", "appending:") | ("NSString", "appendingPathComponent:") => {
                let base = text(self, receiver);
                let part = arg_text(self);
                let joined = if selector == "appending:" {
                    format!("{base}{part}")
                } else if base.is_empty() || base.ends_with('/') {
                    format!("{base}{part}")
                } else {
                    format!("{base}/{part}")
                };
                Some(Ok(FoundationValue::Object(self.nsstring(&joined))))
            }
            ("NSString", "appendingPathExtension:") => {
                let base = text(self, receiver);
                let ext = arg_text(self);
                Some(Ok(FoundationValue::Object(
                    self.nsstring(&format!("{base}.{ext}")),
                )))
            }
            ("NSString", "deletingLastPathComponent") => {
                let base = text(self, receiver);
                let cut = base.trim_end_matches('/');
                let parent = match cut.rfind('/') {
                    Some(0) => "/".to_string(),
                    Some(i) => cut[..i].to_string(),
                    None => String::new(),
                };
                Some(Ok(FoundationValue::Object(self.nsstring(&parent))))
            }
            ("NSString", "deletingPathExtension") => {
                let base = text(self, receiver);
                let stem = match base.rfind('.') {
                    Some(i) if i > base.rfind('/').unwrap_or(0) => base[..i].to_string(),
                    _ => base,
                };
                Some(Ok(FoundationValue::Object(self.nsstring(&stem))))
            }
            ("NSString", "capitalized") => {
                let base = text(self, receiver);
                let out: Vec<String> = base
                    .split(' ')
                    .map(|word| {
                        let mut chars = word.chars();
                        match chars.next() {
                            Some(first) => format!(
                                "{}{}",
                                first.to_ascii_uppercase(),
                                chars.as_str().to_ascii_lowercase()
                            ),
                            None => String::new(),
                        }
                    })
                    .collect();
                Some(Ok(FoundationValue::Object(self.nsstring(&out.join(" ")))))
            }
            ("NSString", "contains:") => {
                let base = text(self, receiver);
                Some(Ok(FoundationValue::Bool(base.contains(&arg_text(self)))))
            }
            ("NSString", "componentsSeparatedBy:") => {
                let base = text(self, receiver);
                let sep = arg_text(self);
                let parts: Vec<String> = if sep.is_empty() {
                    vec![base]
                } else {
                    base.split(&sep).map(str::to_string).collect()
                };
                Some(Ok(FoundationValue::Object(self.make_string_array(&parts))))
            }
            ("NSString", "characterAt:") => {
                let base = text(self, receiver);
                let index = match args.first() {
                    Some(FoundationValue::Int(n)) => *n,
                    _ => 0,
                };
                let units: Vec<u16> = base.encode_utf16().collect();
                let value = usize::try_from(index)
                    .ok()
                    .and_then(|i| units.get(i))
                    .copied()
                    .unwrap_or(0);
                Some(Ok(FoundationValue::Int(i64::from(value))))
            }
            ("NSString", "cString") => Some(Ok(FoundationValue::String(text(self, receiver)))),
            ("NSString", "addingPercentEncodingWithAllowedCharacters:") => {
                let base = text(self, receiver);
                let mut out = String::new();
                for byte in base.bytes() {
                    if byte.is_ascii_alphanumeric()
                        || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/')
                    {
                        out.push(byte as char);
                    } else {
                        out.push_str(&format!("%{byte:02X}"));
                    }
                }
                Some(Ok(FoundationValue::Object(self.nsstring(&out))))
            }
            ("NSString", "commonPrefixWith:options:") => {
                let base = text(self, receiver);
                let other = arg_text(self);
                let prefix: String = base
                    .chars()
                    .zip(other.chars())
                    .take_while(|(a, b)| a == b)
                    .map(|(a, _)| a)
                    .collect();
                Some(Ok(FoundationValue::Object(self.nsstring(&prefix))))
            }
            ("NSArray", "adding:") | ("NSArray", "addingObjectsFrom:") => {
                let count = self.nsarray_count(receiver).unwrap_or(0);
                let mut items: Vec<ObjectId> = (0..count)
                    .filter_map(|i| self.nsarray_object_at(receiver, i).ok())
                    .collect();
                if selector == "adding:" {
                    if let Some(FoundationValue::Object(id)) = args.first() {
                        items.push(*id);
                    }
                } else if let Some(FoundationValue::Object(other)) = args.first() {
                    let other_count = self.nsarray_count(*other).unwrap_or(0);
                    for i in 0..other_count {
                        if let Ok(id) = self.nsarray_object_at(*other, i) {
                            items.push(id);
                        }
                    }
                }
                Some(Ok(FoundationValue::Object(self.nsarray(&items))))
            }
            ("NSArray", "componentsJoinedBy:") => {
                let sep = arg_text(self);
                let count = self.nsarray_count(receiver).unwrap_or(0);
                let parts: Vec<String> = (0..count)
                    .filter_map(|i| self.nsarray_object_at(receiver, i).ok())
                    .map(|id| text(self, id))
                    .collect();
                Some(Ok(FoundationValue::Object(
                    self.nsstring(&parts.join(&sep)),
                )))
            }
            ("NSArray", "contains:") => {
                let count = self.nsarray_count(receiver).unwrap_or(0);
                let found = match args.first() {
                    Some(FoundationValue::Object(want)) => (0..count).any(|i| {
                        self.nsarray_object_at(receiver, i)
                            .is_ok_and(|id| id == *want)
                    }),
                    _ => false,
                };
                Some(Ok(FoundationValue::Bool(found)))
            }
            ("NSArray", "shuffled") => {
                let count = self.nsarray_count(receiver).unwrap_or(0);
                let items: Vec<ObjectId> = (0..count)
                    .filter_map(|i| self.nsarray_object_at(receiver, i).ok())
                    .collect();
                Some(Ok(FoundationValue::Object(self.nsarray(&items))))
            }
            ("NSURL", "appendingPathComponent:")
            | ("NSURL", "appendingPathExtension:")
            | ("NSURL", "deletingLastPathComponent")
            | ("NSURL", "deletingPathExtension")
            | ("NSURL", "resolvingSymlinksInPath") => {
                // Reuse the NSString path rules on the URL
                // string, then re-wrap as NSURL through the
                // existing constructor path.
                let url_text = match self.objects.get(&receiver) {
                    Some(FoundationObject::Url(url)) => url.string.clone(),
                    _ => String::new(),
                };
                let part = arg_text(self);
                let out = match selector {
                    "appendingPathComponent:" => {
                        if url_text.ends_with('/') {
                            format!("{url_text}{part}")
                        } else {
                            format!("{url_text}/{part}")
                        }
                    }
                    "appendingPathExtension:" => format!("{url_text}.{part}"),
                    "deletingLastPathComponent" => {
                        let cut = url_text.trim_end_matches('/');
                        match cut.rfind('/') {
                            Some(i) => cut[..i].to_string(),
                            None => cut.to_string(),
                        }
                    }
                    "deletingPathExtension" => match url_text.rfind('.') {
                        Some(i) if i > url_text.rfind('/').unwrap_or(0) => {
                            url_text[..i].to_string()
                        }
                        _ => url_text,
                    },
                    _ => url_text,
                };
                Some(Ok(FoundationValue::Object(
                    self.alloc(FoundationObject::Url(crate::parse_url(&out))),
                )))
            }
            ("NSObject", "debugDescription") => {
                let class_name = self
                    .class_name_of(receiver)
                    .unwrap_or_else(|_| class.to_string());
                Some(Ok(FoundationValue::Object(
                    self.nsstring(&format!("<{class_name}: {:#x}>", receiver.0)),
                )))
            }
            ("NSObject", "allowsWeakReference") | ("NSObject", "retainWeakReference") => {
                Some(Ok(FoundationValue::Bool(true)))
            }
            ("NSObject", "autoContentAccessingProxy")
            | ("NSObject", "replacementObjectForCoder:") => {
                Some(Ok(FoundationValue::Object(receiver)))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_table_is_sorted_and_sized() {
        assert!(BATCH.len() > 3000, "batch pairs: {}", BATCH.len());
        let mut sorted = BATCH.to_vec();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), BATCH.len());
        assert_eq!(sorted.as_slice(), BATCH);
        assert!(batch_contains("NSString", "appendingPathComponent:"));
        assert!(batch_contains(
            "NSConnection",
            "initWithReceivePort:sendPort:"
        ));
        assert!(!batch_contains("NSString", "length"));
    }

    #[test]
    fn ordered_set_copy_items_init_reaches_wave1() {
        // Regression: the batch tier-3 initializer default
        // shadowed the wave1 NSOrderedSet init, so the set
        // stayed empty.
        let mut rt = FoundationRuntime::new();
        let m = rt.nsstring("m");
        let n = rt.nsstring("n");
        let array = rt.nsarray(&[m, m, n]);
        let set = rt.alloc_default("NSOrderedSet").unwrap();
        rt.send_message(
            "NSOrderedSet",
            "initWithArray:copyItems:",
            set,
            &[FoundationValue::Object(array), FoundationValue::Bool(false)],
        )
        .unwrap();
        let count = rt
            .send_message("NSOrderedSet", "count", set, &[])
            .unwrap();
        assert_eq!(count, FoundationValue::Int(2));
    }

    #[test]
    fn batch_real_string_and_array_behavior() {
        let mut rt = FoundationRuntime::new();
        let base = rt.nsstring("/tmp/dir");
        let part = rt.nsstring("file.txt");
        let joined = rt
            .send_message(
                "NSString",
                "appendingPathComponent:",
                base,
                &[FoundationValue::Object(part)],
            )
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsstring_value(joined).unwrap(), "/tmp/dir/file.txt");
        let parent = rt
            .send_message("NSString", "deletingLastPathComponent", joined, &[])
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsstring_value(parent).unwrap(), "/tmp/dir");

        let a = rt.nsstring("a");
        let b = rt.nsstring("b");
        let array = rt.nsarray(&[a]);
        let grown = rt
            .send_message("NSArray", "adding:", array, &[FoundationValue::Object(b)])
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsarray_count(grown).unwrap(), 2);
        let dash = rt.nsstring("-");
        let joined_text = rt
            .send_message(
                "NSArray",
                "componentsJoinedBy:",
                grown,
                &[FoundationValue::Object(dash)],
            )
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(rt.nsstring_value(joined_text).unwrap(), "a-b");
    }

    #[test]
    fn batch_property_storage_and_typed_defaults() {
        let mut rt = FoundationRuntime::new();
        // Batch-only class: class factory, property
        // round-trip, predicate and count defaults.
        let conn = rt
            .send_class_message("NSConnection", "defaultConnection", &[])
            .unwrap()
            .as_object()
            .unwrap();
        let again = rt
            .send_class_message("NSConnection", "defaultConnection", &[])
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(conn, again);
        let query = rt.alloc(FoundationObject::External {
            addr: 0,
            class: "NSMetadataQuery".to_string(),
        });
        let name = rt.nsstring("main");
        rt.send_message(
            "NSMetadataQuery",
            "setPredicate:",
            query,
            &[FoundationValue::Object(name)],
        )
        .unwrap();
        let read_back = rt
            .send_message("NSMetadataQuery", "predicate", query, &[])
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(read_back, name);
        assert_eq!(
            rt.send_message("NSConnection", "isValid", conn, &[])
                .unwrap(),
            FoundationValue::Bool(false)
        );
    }
}
