#!/bin/sh
# Build the app-gate fixture IPAs (list, tabs, form, scroll,
# network). Each app links
# UIKit/QuartzCore by install name; the guest system image
# supplies the guest dylibs. Outputs:
# ../../tests/fixtures/gate-<name>-app.ipa
#
# Requires NDK r27c at ~/workspace/android-toolchain.
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
NDK="$HOME/workspace/android-toolchain/sdk/ndk/android-ndk-r27c/toolchains/llvm/prebuilt/linux-x86_64/bin"
SDK="$DIR/../stub-sdk/include"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

mkdir -p "$WORK/stub-libs/GuestFoundation.framework" \
  "$WORK/stub-libs/UIKit.framework" \
  "$WORK/stub-libs/WebKit.framework" \
  "$WORK/stub-libs/QuartzCore.framework" \
  "$WORK/stub-libs/UniformTypeIdentifiers.framework" \
  "$WORK/stub-libs/UserNotifications.framework" \
  "$WORK/stub-libs/VideoSubscriberAccount.framework" \
  "$WORK/stub-libs/Vision.framework" \
  "$WORK/stub-libs/WatchConnectivity.framework" \
  "$WORK/stub-libs/VisionKit.framework" \
  "$WORK/stub-libs/XCTest.framework" \
  "$WORK/stub-libs/iAd.framework" \
  "$WORK/stub-libs/os.framework" \
  "$WORK/stub-libs/ARKit.framework" \
  "$WORK/stub-libs/AVFAudio.framework" \
  "$WORK/stub-libs/AVFoundation.framework" \
  "$WORK/stub-libs/AVKit.framework" \
  "$WORK/stub-libs/AVRouting.framework" \
  "$WORK/stub-libs/AVSystemRouting.framework" \
  "$WORK/stub-libs/Accessibility.framework" \
  "$WORK/stub-libs/CoreFoundation.framework" \
  "$WORK/stub-libs/Foundation.framework"
cp "$DIR/stub-libs/GuestFoundation.tbd" "$WORK/stub-libs/GuestFoundation.framework/GuestFoundation.tbd"
cp "$DIR/stub-libs/UIKit.tbd" "$WORK/stub-libs/UIKit.framework/UIKit.tbd"
cp "$DIR/stub-libs/WebKit.tbd" "$WORK/stub-libs/WebKit.framework/WebKit.tbd"
cp "$DIR/stub-libs/QuartzCore.tbd" "$WORK/stub-libs/QuartzCore.framework/QuartzCore.tbd"
cp "$DIR/stub-libs/UniformTypeIdentifiers.tbd" "$WORK/stub-libs/UniformTypeIdentifiers.framework/UniformTypeIdentifiers.tbd"
cp "$DIR/stub-libs/UserNotifications.tbd" "$WORK/stub-libs/UserNotifications.framework/UserNotifications.tbd"
cp "$DIR/stub-libs/VideoSubscriberAccount.tbd" "$WORK/stub-libs/VideoSubscriberAccount.framework/VideoSubscriberAccount.tbd"
cp "$DIR/stub-libs/Vision.tbd" "$WORK/stub-libs/Vision.framework/Vision.tbd"
cp "$DIR/stub-libs/WatchConnectivity.tbd" "$WORK/stub-libs/WatchConnectivity.framework/WatchConnectivity.tbd"
cp "$DIR/stub-libs/VisionKit.tbd" "$WORK/stub-libs/VisionKit.framework/VisionKit.tbd"
cp "$DIR/stub-libs/XCTest.tbd" "$WORK/stub-libs/XCTest.framework/XCTest.tbd"
cp "$DIR/stub-libs/iAd.tbd" "$WORK/stub-libs/iAd.framework/iAd.tbd"
cp "$DIR/stub-libs/os.tbd" "$WORK/stub-libs/os.framework/os.tbd"
cp "$DIR/stub-libs/ARKit.tbd" "$WORK/stub-libs/ARKit.framework/ARKit.tbd"
cp "$DIR/stub-libs/AVFAudio.tbd" "$WORK/stub-libs/AVFAudio.framework/AVFAudio.tbd"
cp "$DIR/stub-libs/AVFoundation.tbd" "$WORK/stub-libs/AVFoundation.framework/AVFoundation.tbd"
cp "$DIR/stub-libs/AVKit.tbd" "$WORK/stub-libs/AVKit.framework/AVKit.tbd"
cp "$DIR/stub-libs/AVRouting.tbd" "$WORK/stub-libs/AVRouting.framework/AVRouting.tbd"
cp "$DIR/stub-libs/AVSystemRouting.tbd" "$WORK/stub-libs/AVSystemRouting.framework/AVSystemRouting.tbd"
cp "$DIR/stub-libs/Accessibility.tbd" "$WORK/stub-libs/Accessibility.framework/Accessibility.tbd"
cp "$DIR/../build-calculator/stub-libs/CoreFoundation.tbd" "$WORK/stub-libs/CoreFoundation.framework/CoreFoundation.tbd"
cp "$DIR/../build-calculator/stub-libs/Foundation.tbd" "$WORK/stub-libs/Foundation.framework/Foundation.tbd"
if ! grep -q "OBJC_CLASS_\$_NSURLRequest," "$WORK/stub-libs/Foundation.framework/Foundation.tbd"; then
  python3 - "$WORK/stub-libs/Foundation.framework/Foundation.tbd" <<'PYEOF'
import pathlib, sys
path = pathlib.Path(sys.argv[1])
text = path.read_text()
extra = ("_OBJC_CLASS_$_NSURLRequest, _OBJC_METACLASS_$_NSURLRequest, "
         "_OBJC_CLASS_$_NSError, _OBJC_METACLASS_$_NSError, "
         "_OBJC_CLASS_$_NSNotificationCenter, _OBJC_METACLASS_$_NSNotificationCenter, "
         "_OBJC_CLASS_$_NSNotification, _OBJC_METACLASS_$_NSNotification, "
         "_OBJC_CLASS_$_NSDateFormatter, _OBJC_METACLASS_$_NSDateFormatter, "
         "_OBJC_CLASS_$_NSTimeZone, _OBJC_METACLASS_$_NSTimeZone, "
         "_OBJC_CLASS_$_NSLocale, _OBJC_METACLASS_$_NSLocale, "
         "_OBJC_CLASS_$_NSURLComponents, _OBJC_METACLASS_$_NSURLComponents, "
         "_OBJC_CLASS_$_NSURLQueryItem, _OBJC_METACLASS_$_NSURLQueryItem, "
         "_OBJC_CLASS_$_NSCalendar, _OBJC_METACLASS_$_NSCalendar, "
         "_OBJC_CLASS_$_NSDateComponents, _OBJC_METACLASS_$_NSDateComponents, "
         "_OBJC_CLASS_$_NSNumberFormatter, _OBJC_METACLASS_$_NSNumberFormatter, "
         "_OBJC_CLASS_$_NSData, _OBJC_METACLASS_$_NSData, "
         "_OBJC_CLASS_$_NSMutableData, _OBJC_METACLASS_$_NSMutableData, "
         "_OBJC_CLASS_$_NSUUID, _OBJC_METACLASS_$_NSUUID, "
         "_OBJC_CLASS_$_NSFileManager, _OBJC_METACLASS_$_NSFileManager, "
         "_OBJC_CLASS_$_NSRegularExpression, _OBJC_METACLASS_$_NSRegularExpression, "
         "_OBJC_CLASS_$_NSTextCheckingResult, _OBJC_METACLASS_$_NSTextCheckingResult, "
         "_OBJC_CLASS_$_NSScanner, _OBJC_METACLASS_$_NSScanner, "
         "_OBJC_CLASS_$_NSCharacterSet, _OBJC_METACLASS_$_NSCharacterSet, "
         "_OBJC_CLASS_$_NSISO8601DateFormatter, _OBJC_METACLASS_$_NSISO8601DateFormatter, "
         "_OBJC_CLASS_$_NSByteCountFormatter, _OBJC_METACLASS_$_NSByteCountFormatter, "
         "_OBJC_CLASS_$_NSDateInterval, _OBJC_METACLASS_$_NSDateInterval, "
         "_OBJC_CLASS_$_NSDateIntervalFormatter, _OBJC_METACLASS_$_NSDateIntervalFormatter, "
         "_OBJC_CLASS_$_NSRelativeDateTimeFormatter, _OBJC_METACLASS_$_NSRelativeDateTimeFormatter, "
         "_OBJC_CLASS_$_NSDateComponentsFormatter, _OBJC_METACLASS_$_NSDateComponentsFormatter, "
         "_OBJC_CLASS_$_NSListFormatter, _OBJC_METACLASS_$_NSListFormatter, "
         "_OBJC_CLASS_$_NSPersonNameComponents, "
         "_OBJC_METACLASS_$_NSPersonNameComponents, "
         "_OBJC_CLASS_$_NSPersonNameComponentsFormatter, "
         "_OBJC_METACLASS_$_NSPersonNameComponentsFormatter, "
         "_OBJC_CLASS_$_NSEnergyFormatter, "
         "_OBJC_METACLASS_$_NSEnergyFormatter, "
         "_OBJC_CLASS_$_NSMassFormatter, "
         "_OBJC_METACLASS_$_NSMassFormatter, "
         "_OBJC_CLASS_$_NSLengthFormatter, "
         "_OBJC_METACLASS_$_NSLengthFormatter, "
         "_OBJC_CLASS_$_NSUndoManager, "
         "_OBJC_METACLASS_$_NSUndoManager, "
         "_OBJC_CLASS_$_NSProgress, "
         "_OBJC_METACLASS_$_NSProgress, "
         "_OBJC_CLASS_$_NSOperation, "
         "_OBJC_METACLASS_$_NSOperation, "
         "_OBJC_CLASS_$_NSBlockOperation, "
         "_OBJC_METACLASS_$_NSBlockOperation, "
         "_OBJC_CLASS_$_NSOperationQueue, "
         "_OBJC_METACLASS_$_NSOperationQueue, "
         "_OBJC_CLASS_$_NSInvocationOperation, "
         "_OBJC_METACLASS_$_NSInvocationOperation, "
         "_OBJC_CLASS_$_NSInvocation, "
         "_OBJC_METACLASS_$_NSInvocation, "
         "_OBJC_CLASS_$_NSMethodSignature, "
         "_OBJC_METACLASS_$_NSMethodSignature, "
         "_OBJC_CLASS_$_NSAffineTransform, "
         "_OBJC_METACLASS_$_NSAffineTransform, "
         "_OBJC_CLASS_$_NSValueTransformer, "
         "_OBJC_METACLASS_$_NSValueTransformer, "
         "_OBJC_CLASS_$_NSLock, _OBJC_METACLASS_$_NSLock, "
         "_OBJC_CLASS_$_NSRecursiveLock, "
         "_OBJC_METACLASS_$_NSRecursiveLock, "
         "_OBJC_CLASS_$_NSCondition, "
         "_OBJC_METACLASS_$_NSCondition, "
         "_OBJC_CLASS_$_NSConditionLock, "
         "_OBJC_METACLASS_$_NSConditionLock, "
         "_OBJC_CLASS_$_NSHashTable, _OBJC_METACLASS_$_NSHashTable, "
         "_OBJC_CLASS_$_NSMapTable, _OBJC_METACLASS_$_NSMapTable, "
         "_OBJC_CLASS_$_NSPointerArray, "
         "_OBJC_METACLASS_$_NSPointerArray, "
         "_OBJC_CLASS_$_NSPointerFunctions, "
         "_OBJC_METACLASS_$_NSPointerFunctions, "
         "_OBJC_CLASS_$_NSPipe, _OBJC_METACLASS_$_NSPipe, "
         "_OBJC_CLASS_$_NSFileHandle, "
         "_OBJC_METACLASS_$_NSFileHandle, "
         "_OBJC_CLASS_$_NSDataDetector, "
         "_OBJC_METACLASS_$_NSDataDetector, "
         "_OBJC_CLASS_$_NSOrthography, "
         "_OBJC_METACLASS_$_NSOrthography, "
         "_OBJC_CLASS_$_NSLinguisticTagger, "
         "_OBJC_METACLASS_$_NSLinguisticTagger, "
         "_OBJC_CLASS_$_NSXMLParser, "
         "_OBJC_METACLASS_$_NSXMLParser, "
         "_OBJC_CLASS_$_NSInputStream, "
         "_OBJC_METACLASS_$_NSInputStream, "
         "_OBJC_CLASS_$_NSFileWrapper, "
         "_OBJC_METACLASS_$_NSFileWrapper, "
         "_OBJC_CLASS_$_NSStream, _OBJC_METACLASS_$_NSStream, "
         "_OBJC_CLASS_$_NSOutputStream, "
         "_OBJC_METACLASS_$_NSOutputStream, "
         "_OBJC_CLASS_$_NSRunLoop, _OBJC_METACLASS_$_NSRunLoop, "
         "_OBJC_CLASS_$_NSHTTPCookie, "
         "_OBJC_METACLASS_$_NSHTTPCookie, "
         "_OBJC_CLASS_$_NSHTTPCookieStorage, "
         "_OBJC_METACLASS_$_NSHTTPCookieStorage, "
         "_OBJC_CLASS_$_NSHost, _OBJC_METACLASS_$_NSHost, "
         "_OBJC_CLASS_$_NSNetService, _OBJC_METACLASS_$_NSNetService, "
         "_OBJC_CLASS_$_NSNetServiceBrowser, "
         "_OBJC_METACLASS_$_NSNetServiceBrowser, "
         "_OBJC_CLASS_$_NSUbiquitousKeyValueStore, "
         "_OBJC_METACLASS_$_NSUbiquitousKeyValueStore, "
         "_OBJC_CLASS_$_NSFileCoordinator, "
         "_OBJC_METACLASS_$_NSFileCoordinator, "
         "_OBJC_CLASS_$_NSFileAccessIntent, "
         "_OBJC_METACLASS_$_NSFileAccessIntent, "
         "_OBJC_CLASS_$_NSItemProvider, "
         "_OBJC_METACLASS_$_NSItemProvider, "
         "_OBJC_CLASS_$_NSFilePromiseProvider, "
         "_OBJC_METACLASS_$_NSFilePromiseProvider, "
         "_OBJC_CLASS_$_NSFileProviderDomain, "
         "_OBJC_METACLASS_$_NSFileProviderDomain, "
         "_OBJC_CLASS_$_NSFileProviderManager, "
         "_OBJC_METACLASS_$_NSFileProviderManager, "
         "_OBJC_CLASS_$_NSFileProviderService, "
         "_OBJC_METACLASS_$_NSFileProviderService, "
         "_OBJC_CLASS_$_NSMetadataItem, "
         "_OBJC_CLASS_$_NSMetadataQueryResultGroup, "
         "_OBJC_METACLASS_$_NSMetadataQueryResultGroup, "
         "_OBJC_CLASS_$_NSMetadataQueryAttributeValueTuple, "
         "_OBJC_METACLASS_$_NSMetadataQueryAttributeValueTuple, "
         "_OBJC_METACLASS_$_NSMetadataItem, "
         "_OBJC_CLASS_$_NSNotificationQueue, "
         "_OBJC_METACLASS_$_NSNotificationQueue, "
         "_OBJC_CLASS_$_NSExtensionItem, "
         "_OBJC_METACLASS_$_NSExtensionItem, "
         "_OBJC_CLASS_$_NSBackgroundActivityScheduler, "
         "_OBJC_METACLASS_$_NSBackgroundActivityScheduler, "
         "_OBJC_CLASS_$_NSAttributedStringMarkdownSourcePosition, "
         "_OBJC_METACLASS_$_NSAttributedStringMarkdownSourcePosition, "
         "_OBJC_CLASS_$_NSMetadataQuery, "
         "_OBJC_METACLASS_$_NSMetadataQuery, "
         "_OBJC_CLASS_$_NSSortDescriptor, "
         "_OBJC_METACLASS_$_NSSortDescriptor, "
         "_OBJC_CLASS_$_NSMutableCharacterSet, _OBJC_METACLASS_$_NSMutableCharacterSet, "
         "_OBJC_CLASS_$_NSDecimalNumber, _OBJC_METACLASS_$_NSDecimalNumber, "
         "_OBJC_CLASS_$_NSDecimalNumberHandler, _OBJC_METACLASS_$_NSDecimalNumberHandler, "
         "_OBJC_CLASS_$_NSException, _OBJC_METACLASS_$_NSException, "
         "_OBJC_CLASS_$_NSAssertionHandler, _OBJC_METACLASS_$_NSAssertionHandler, "
         "_OBJC_CLASS_$_NSProcessInfo, _OBJC_METACLASS_$_NSProcessInfo, "
         "_OBJC_CLASS_$_NSURLResponse, _OBJC_METACLASS_$_NSURLResponse, "
         "_OBJC_CLASS_$_NSHTTPURLResponse, _OBJC_METACLASS_$_NSHTTPURLResponse, "
         "_OBJC_CLASS_$_NSCachedURLResponse, _OBJC_METACLASS_$_NSCachedURLResponse, "
         "_OBJC_CLASS_$_NSURLCredential, _OBJC_METACLASS_$_NSURLCredential, "
         "_OBJC_CLASS_$_NSURLProtectionSpace, _OBJC_METACLASS_$_NSURLProtectionSpace, "
         "_OBJC_CLASS_$_NSURLAuthenticationChallenge, _OBJC_METACLASS_$_NSURLAuthenticationChallenge, "
         "_OBJC_CLASS_$_NSURLCredentialStorage, _OBJC_METACLASS_$_NSURLCredentialStorage, "
         "_OBJC_CLASS_$_NSURLCache, _OBJC_METACLASS_$_NSURLCache, "
         "_OBJC_CLASS_$_NSURLSessionTaskMetrics, _OBJC_METACLASS_$_NSURLSessionTaskMetrics, "
         "_OBJC_CLASS_$_NSURLSessionTaskTransactionMetrics, _OBJC_METACLASS_$_NSURLSessionTaskTransactionMetrics, "
         "_OBJC_CLASS_$_NSURLSessionConfiguration, _OBJC_METACLASS_$_NSURLSessionConfiguration, "
         "_OBJC_CLASS_$_NSURLSession, _OBJC_METACLASS_$_NSURLSession, "
         "_OBJC_CLASS_$_NSURLProtocol, _OBJC_METACLASS_$_NSURLProtocol, "
         "_OBJC_CLASS_$_NSURLConnection, _OBJC_METACLASS_$_NSURLConnection, "
         "_OBJC_CLASS_$_NSURLDownload, _OBJC_METACLASS_$_NSURLDownload, "
         "_OBJC_CLASS_$_NSBundleResourceRequest, _OBJC_METACLASS_$_NSBundleResourceRequest, "
         "_OBJC_CLASS_$_NSFileVersion, _OBJC_METACLASS_$_NSFileVersion, "
         "_OBJC_CLASS_$_NSMachPort, _OBJC_METACLASS_$_NSMachPort, "
         "_OBJC_CLASS_$_NSMessagePort, _OBJC_METACLASS_$_NSMessagePort, "
         "_OBJC_CLASS_$_NSMachBootstrapServer, _OBJC_METACLASS_$_NSMachBootstrapServer, "
         "_OBJC_CLASS_$_NSMessagePortNameServer, _OBJC_METACLASS_$_NSMessagePortNameServer, "
         "_OBJC_CLASS_$_NSSocketPort, _OBJC_METACLASS_$_NSSocketPort, "
         "_OBJC_CLASS_$_NSDistributedLock, _OBJC_METACLASS_$_NSDistributedLock, "
         "_OBJC_CLASS_$_NSPortCoder, _OBJC_METACLASS_$_NSPortCoder, "
         "_OBJC_CLASS_$_NSDistantObject, _OBJC_METACLASS_$_NSDistantObject, "
         "_OBJC_CLASS_$_NSConnection, _OBJC_METACLASS_$_NSConnection, "
         "_OBJC_CLASS_$_NSProtocolChecker, _OBJC_METACLASS_$_NSProtocolChecker, "
         "_OBJC_CLASS_$_NSDistantObjectRequest, _OBJC_METACLASS_$_NSDistantObjectRequest, "
         "_OBJC_CLASS_$_NSAttributedStringMarkdownParsingOptions, _OBJC_METACLASS_$_NSAttributedStringMarkdownParsingOptions, "
         "_OBJC_CLASS_$_NSClassDescription, _OBJC_METACLASS_$_NSClassDescription, "
         "_OBJC_CLASS_$_NSScriptClassDescription, _OBJC_METACLASS_$_NSScriptClassDescription, "
         "_OBJC_CLASS_$_NSScriptCoercionHandler, _OBJC_METACLASS_$_NSScriptCoercionHandler, "
         "_OBJC_CLASS_$_NSScriptCommand, _OBJC_METACLASS_$_NSScriptCommand, "
         "_OBJC_CLASS_$_NSScriptCommandDescription, _OBJC_METACLASS_$_NSScriptCommandDescription, "
         "_OBJC_CLASS_$_NSScriptExecutionContext, _OBJC_METACLASS_$_NSScriptExecutionContext, "
         "_OBJC_CLASS_$_NSScriptObjectSpecifier, _OBJC_METACLASS_$_NSScriptObjectSpecifier, "
         "_OBJC_CLASS_$_NSScriptSuiteRegistry, _OBJC_METACLASS_$_NSScriptSuiteRegistry, "
         "_OBJC_CLASS_$_NSScriptWhoseTest, _OBJC_METACLASS_$_NSScriptWhoseTest, "
         "_OBJC_CLASS_$_NSLogicalTest, _OBJC_METACLASS_$_NSLogicalTest, "
         "_OBJC_CLASS_$_NSSpecifierTest, _OBJC_METACLASS_$_NSSpecifierTest, "
         "_OBJC_CLASS_$_NSIndexSpecifier, _OBJC_METACLASS_$_NSIndexSpecifier, "
         "_OBJC_CLASS_$_NSNameSpecifier, _OBJC_METACLASS_$_NSNameSpecifier, "
         "_OBJC_CLASS_$_NSPropertySpecifier, _OBJC_METACLASS_$_NSPropertySpecifier, "
         "_OBJC_CLASS_$_NSRangeSpecifier, _OBJC_METACLASS_$_NSRangeSpecifier, "
         "_OBJC_CLASS_$_NSUniqueIDSpecifier, _OBJC_METACLASS_$_NSUniqueIDSpecifier, "
         "_OBJC_CLASS_$_NSRelativeSpecifier, _OBJC_METACLASS_$_NSRelativeSpecifier, "
         "_OBJC_CLASS_$_NSWhoseSpecifier, _OBJC_METACLASS_$_NSWhoseSpecifier, "
         "_OBJC_CLASS_$_NSMiddleSpecifier, _OBJC_METACLASS_$_NSMiddleSpecifier, "
         "_OBJC_CLASS_$_NSPositionalSpecifier, _OBJC_METACLASS_$_NSPositionalSpecifier, "
         "_OBJC_CLASS_$_NSCountCommand, _OBJC_METACLASS_$_NSCountCommand, "
         "_OBJC_CLASS_$_NSExistsCommand, _OBJC_METACLASS_$_NSExistsCommand, "
         "_OBJC_CLASS_$_NSGetCommand, _OBJC_METACLASS_$_NSGetCommand, "
         "_OBJC_CLASS_$_NSCloneCommand, _OBJC_METACLASS_$_NSCloneCommand, "
         "_OBJC_CLASS_$_NSDeleteCommand, _OBJC_METACLASS_$_NSDeleteCommand, "
         "_OBJC_CLASS_$_NSMoveCommand, _OBJC_METACLASS_$_NSMoveCommand, "
         "_OBJC_CLASS_$_NSSetCommand, _OBJC_METACLASS_$_NSSetCommand, "
         "_OBJC_CLASS_$_NSCloseCommand, _OBJC_METACLASS_$_NSCloseCommand, "
         "_OBJC_CLASS_$_NSCreateCommand, _OBJC_METACLASS_$_NSCreateCommand, "
         "_OBJC_CLASS_$_NSQuitCommand, _OBJC_METACLASS_$_NSQuitCommand, "
         "_OBJC_CLASS_$_NSRandomSpecifier, _OBJC_METACLASS_$_NSRandomSpecifier, "
         "_OBJC_CLASS_$_NSAppleEventDescriptor, _OBJC_METACLASS_$_NSAppleEventDescriptor, "
         "_OBJC_CLASS_$_NSAppleEventManager, _OBJC_METACLASS_$_NSAppleEventManager, "
         "_OBJC_CLASS_$_NSAppleScript, _OBJC_METACLASS_$_NSAppleScript, "
         "_OBJC_CLASS_$_NSCalendarDate, _OBJC_METACLASS_$_NSCalendarDate, "
         "_OBJC_CLASS_$_NSExtensionContext, _OBJC_METACLASS_$_NSExtensionContext, "
         "_OBJC_CLASS_$_NSGarbageCollector, _OBJC_METACLASS_$_NSGarbageCollector, "
         "_OBJC_CLASS_$_NSMorphology, _OBJC_METACLASS_$_NSMorphology, "
         "_OBJC_CLASS_$_NSMorphologyCustomPronoun, _OBJC_METACLASS_$_NSMorphologyCustomPronoun, "
         "_OBJC_CLASS_$_NSMorphologyPronoun, _OBJC_METACLASS_$_NSMorphologyPronoun, "
         "_OBJC_CLASS_$_NSPresentationIntent, _OBJC_METACLASS_$_NSPresentationIntent, "
         "_OBJC_CLASS_$_NSProxy, _OBJC_METACLASS_$_NSProxy, "
         "_OBJC_CLASS_$_NSURLHandle, _OBJC_METACLASS_$_NSURLHandle, "
         "_OBJC_CLASS_$_NSUserNotification, _OBJC_METACLASS_$_NSUserNotification, "
         "_OBJC_CLASS_$_NSUserNotificationAction, _OBJC_METACLASS_$_NSUserNotificationAction, "
         "_OBJC_CLASS_$_NSUserNotificationCenter, _OBJC_METACLASS_$_NSUserNotificationCenter, "
         "_OBJC_CLASS_$_NSCoder, _OBJC_METACLASS_$_NSCoder, "
         "_OBJC_CLASS_$_NSXPCCoder, _OBJC_METACLASS_$_NSXPCCoder, "
         "_OBJC_CLASS_$_NSUserScriptTask, _OBJC_METACLASS_$_NSUserScriptTask, "
         "_OBJC_CLASS_$_NSUserUnixTask, _OBJC_METACLASS_$_NSUserUnixTask, "
         "_OBJC_CLASS_$_NSUserAppleScriptTask, _OBJC_METACLASS_$_NSUserAppleScriptTask, "
         "_OBJC_CLASS_$_NSUserAutomatorTask, _OBJC_METACLASS_$_NSUserAutomatorTask, "
         "_OBJC_CLASS_$_NSSpellServer, _OBJC_METACLASS_$_NSSpellServer, "
         "_OBJC_CLASS_$_NSInflectionRule, _OBJC_METACLASS_$_NSInflectionRule, "
         "_OBJC_CLASS_$_NSInflectionRuleExplicit, _OBJC_METACLASS_$_NSInflectionRuleExplicit, "
         "_OBJC_CLASS_$_NSTermOfAddress, _OBJC_METACLASS_$_NSTermOfAddress, "
         "_OBJC_CLASS_$_NSLocalizedNumberFormatRule, _OBJC_METACLASS_$_NSLocalizedNumberFormatRule, "
         "_OBJC_CLASS_$_NSFileSecurity, _OBJC_METACLASS_$_NSFileSecurity, "
         "_OBJC_CLASS_$_NSKeyValueObservation, _OBJC_METACLASS_$_NSKeyValueObservation, "
         "_OBJC_CLASS_$_NSKeyValueSharedObserversSnapshot, _OBJC_METACLASS_$_NSKeyValueSharedObserversSnapshot, "
         "_OBJC_CLASS_$_NSPurgeableData, _OBJC_METACLASS_$_NSPurgeableData, "
         "_OBJC_CLASS_$_NSXPCListenerEndpoint, _OBJC_METACLASS_$_NSXPCListenerEndpoint, "
         "_OBJC_CLASS_$_NSSocketPortNameServer, _OBJC_METACLASS_$_NSSocketPortNameServer, "
         "_OBJC_CLASS_$_NSBundle, _OBJC_METACLASS_$_NSBundle, "
         "_OBJC_CLASS_$_NSPort, _OBJC_METACLASS_$_NSPort, "
         "_OBJC_CLASS_$_NSURLSessionTask, _OBJC_METACLASS_$_NSURLSessionTask, "
         "_OBJC_CLASS_$_NSURLSessionDataTask, _OBJC_METACLASS_$_NSURLSessionDataTask, "
         "_OBJC_CLASS_$_NSURLSessionDownloadTask, _OBJC_METACLASS_$_NSURLSessionDownloadTask, "
         "_OBJC_CLASS_$_NSURLSessionUploadTask, _OBJC_METACLASS_$_NSURLSessionUploadTask, "
         "_OBJC_CLASS_$_NSURLSessionStreamTask, _OBJC_METACLASS_$_NSURLSessionStreamTask, "
         "_OBJC_CLASS_$_NSURLSessionWebSocketTask, _OBJC_METACLASS_$_NSURLSessionWebSocketTask, "
         "_OBJC_CLASS_$_NSURLSessionWebSocketMessage, _OBJC_METACLASS_$_NSURLSessionWebSocketMessage, "
         "_OBJC_CLASS_$_NSThread, _OBJC_METACLASS_$_NSThread, "
         "_OBJC_CLASS_$_NSOrderedSet, _OBJC_METACLASS_$_NSOrderedSet, "
         "_OBJC_CLASS_$_NSMutableOrderedSet, _OBJC_METACLASS_$_NSMutableOrderedSet, "
         "_OBJC_CLASS_$_NSCountedSet, _OBJC_METACLASS_$_NSCountedSet, "
         "_OBJC_CLASS_$_NSSet, _OBJC_METACLASS_$_NSSet, "
         "_OBJC_CLASS_$_NSMutableSet, _OBJC_METACLASS_$_NSMutableSet, "
         "_OBJC_CLASS_$_NSEnumerator, _OBJC_METACLASS_$_NSEnumerator, "
         "_OBJC_CLASS_$_NSPredicate, _OBJC_METACLASS_$_NSPredicate, "
         "_OBJC_CLASS_$_NSCompoundPredicate, _OBJC_METACLASS_$_NSCompoundPredicate, "
         "_OBJC_CLASS_$_NSComparisonPredicate, _OBJC_METACLASS_$_NSComparisonPredicate, "
         "_OBJC_CLASS_$_NSExpression, _OBJC_METACLASS_$_NSExpression, "
         "_OBJC_CLASS_$_NSSortDescriptor, _OBJC_METACLASS_$_NSSortDescriptor, "
         "_OBJC_CLASS_$_NSKeyedArchiver, _OBJC_METACLASS_$_NSKeyedArchiver, "
         "_OBJC_CLASS_$_NSKeyedUnarchiver, _OBJC_METACLASS_$_NSKeyedUnarchiver, "
         "_OBJC_CLASS_$_NSPropertyListSerialization, "
         "_OBJC_METACLASS_$_NSPropertyListSerialization, "
         "_OBJC_CLASS_$_NSAttributedString, _OBJC_METACLASS_$_NSAttributedString, "
         "_OBJC_CLASS_$_NSMutableAttributedString, _OBJC_METACLASS_$_NSMutableAttributedString, "
         "_OBJC_CLASS_$_NSParagraphStyle, _OBJC_METACLASS_$_NSParagraphStyle, "
         "_OBJC_CLASS_$_NSMutableParagraphStyle, _OBJC_METACLASS_$_NSMutableParagraphStyle, "
         "_OBJC_CLASS_$_NSTextTab, _OBJC_METACLASS_$_NSTextTab, "
         "_OBJC_CLASS_$_NSMeasurement, _OBJC_METACLASS_$_NSMeasurement, "
         "_OBJC_CLASS_$_NSUnit, _OBJC_METACLASS_$_NSUnit, "
         "_OBJC_CLASS_$_NSDimension, _OBJC_METACLASS_$_NSDimension, "
         "_OBJC_CLASS_$_NSUnitLength, _OBJC_METACLASS_$_NSUnitLength, "
         "_OBJC_CLASS_$_NSUnitMass, _OBJC_METACLASS_$_NSUnitMass, "
         "_OBJC_CLASS_$_NSUnitDuration, _OBJC_METACLASS_$_NSUnitDuration, "
         "_OBJC_CLASS_$_NSUnitTemperature, _OBJC_METACLASS_$_NSUnitTemperature, "
         "_OBJC_CLASS_$_NSUnitConverter, _OBJC_METACLASS_$_NSUnitConverter, "
         "_OBJC_CLASS_$_NSUnitConverterLinear, _OBJC_METACLASS_$_NSUnitConverterLinear, "
         "_OBJC_CLASS_$_NSMeasurementFormatter, _OBJC_METACLASS_$_NSMeasurementFormatter, "
         "_OBJC_CLASS_$_NSNumberFormatter, _OBJC_METACLASS_$_NSNumberFormatter, "
         "_OBJC_CLASS_$_NSURL, _OBJC_METACLASS_$_NSURL, "
         "_OBJC_CLASS_$_NSDate, _OBJC_METACLASS_$_NSDate, "
         "_OBJC_CLASS_$_NSMutableData, _OBJC_METACLASS_$_NSMutableData, "
         "_OBJC_CLASS_$_NSCache, _OBJC_METACLASS_$_NSCache, ")
text = text.replace("symbols: [ ", "symbols: [ " + extra, 1)
path.write_text(text)
PYEOF
fi
cp "$DIR/stub-libs/libobjc.tbd" "$WORK/stub-libs/libobjc.tbd"
cp "$DIR/stub-libs/libSystem-bridge.tbd" "$WORK/stub-libs/libSystem.tbd"

build_one() {
  name="$1"; exe="$2"; bundle="$3"; arch="${4:-arm64}"; extra="${5:-}"
  "$NDK/clang" -target "$arch-apple-ios" -nostdlib -ffreestanding \
    -fno-stack-protector -fno-objc-arc \
    -I "$SDK" -I "$DIR/src" \
    -c "$DIR/fixture-gate/$name/main.m" -o "$WORK/$name.o"
  "$NDK/ld64.lld" -arch "$arch" -platform_version ios 15.0 18.0 \
    -F "$WORK/stub-libs" -L "$WORK/stub-libs" \
    "$WORK/$name.o" \
    -framework UIKit -framework QuartzCore -framework GuestFoundation $extra \
    -framework Foundation -framework CoreFoundation -lobjc -lSystem \
    -o "$WORK/$exe"
  if [ "$arch" = arm64e ]; then
    # ld64.lld leaves CPU subtype 0; real arm64e binaries
    # carry subtype 2. Patch the mach header word.
    python3 -c "import struct,sys; b=bytearray(open(sys.argv[1],'rb').read()); b[8:12]=struct.pack('<I',2); open(sys.argv[1],'wb').write(b)" "$WORK/$exe"
  fi
  python3 "$DIR/fixture-samples/package_ipa.py" "$WORK/$exe" \
    "$DIR/../../tests/fixtures/gate-$name-app.ipa" "$exe" "$bundle" "$name"
  echo "built gate-$name-app.ipa"
}

build_one list GateListApp com.example.gate.list
build_one tabs GateTabsApp com.example.gate.tabs
build_one nav GateNavApp com.example.gate.nav
build_one modal GateModalApp com.example.gate.modal
build_one alert GateAlertApp com.example.gate.alert
build_one form GateFormApp com.example.gate.form
build_one scroll GateScrollApp com.example.gate.scroll
build_one picker GatePickerApp com.example.gate.picker
build_one network GateNetworkApp com.example.gate.network
build_one svc GateSvcApp com.example.gate.svc
build_one search GateSearchApp com.example.gate.search
build_one arm64e GateArm64eApp com.example.gate.arm64e arm64e
build_one controls GateControlsApp com.example.gate.controls
build_one datepicker GateDatePickerApp com.example.gate.datepicker
build_one table GateTableApp com.example.gate.table
build_one text GateTextApp com.example.gate.text
build_one value GateValueApp com.example.gate.value
build_one searchscope GateSearchScopeApp com.example.gate.searchscope
build_one pagecontrol GatePageControlApp com.example.gate.pagecontrol
build_one textview GateTextViewApp com.example.gate.textview
build_one refresh GateRefreshApp com.example.gate.refresh
build_one progress GateProgressApp com.example.gate.progress
build_one config GateConfigApp com.example.gate.config
build_one scene GateSceneApp com.example.gate.scene
build_one effect GateEffectApp com.example.gate.effect
build_one collection GateCollectionApp com.example.gate.collection
build_one toolbar GateToolbarApp com.example.gate.toolbar
build_one stack GateStackApp com.example.gate.stack
build_one imageview GateImageViewApp com.example.gate.imageview
build_one paging GatePagingApp com.example.gate.paging
build_one web GateWebApp com.example.gate.web arm64 "-framework WebKit"
build_one pasteboard GatePasteboardApp com.example.gate.pasteboard
build_one notify GateNotifyApp com.example.gate.notify
build_one gesture GateGestureApp com.example.gate.gesture
build_one defaults GateDefaultsApp com.example.gate.defaults
build_one timer GateTimerApp com.example.gate.timer
build_one json GateJsonApp com.example.gate.json
build_one date GateDateApp com.example.gate.date
build_one url GateUrlApp com.example.gate.url
build_one calendar GateCalendarApp com.example.gate.calendar
build_one numberformat GateNumberFormatApp com.example.gate.numberformat
build_one datauuid GateDataUuidApp com.example.gate.datauuid
build_one regex GateRegexApp com.example.gate.regex
build_one scanner GateScannerApp com.example.gate.scanner
build_one decimal GateDecimalApp com.example.gate.decimal
build_one orderedset GateOrderedSetApp com.example.gate.orderedset
build_one indexset GateIndexSetApp com.example.gate.indexset
build_one filemanager GateFileManagerApp com.example.gate.filemanager
build_one archive GateArchiveApp com.example.gate.archive
build_one predicate GatePredicateApp com.example.gate.predicate
build_one attributed GateAttributedApp com.example.gate.attributed
build_one measurement GateMeasurementApp com.example.gate.measurement
build_one indexpath GateIndexPathApp com.example.gate.indexpath
build_one cache GateCacheApp com.example.gate.cache
build_one charset GateCharsetApp com.example.gate.charset
build_one iso8601 GateIso8601App com.example.gate.iso8601
build_one bytecount GateByteCountApp com.example.gate.bytecount
build_one dateinterval GateDateIntervalApp com.example.gate.dateinterval
build_one intervalformat GateIntervalFormatApp com.example.gate.intervalformat
build_one relativedate GateRelativeDateApp com.example.gate.relativedate
build_one componentsformat GateComponentsFormatApp com.example.gate.componentsformat
build_one listformat GateListFormatApp com.example.gate.listformat
build_one personname GatePersonNameApp com.example.gate.personname
build_one energy GateEnergyApp com.example.gate.energy
build_one mass GateMassApp com.example.gate.mass
build_one length GateLengthApp com.example.gate.length
build_one undo GateUndoApp com.example.gate.undo
build_one nsprogress GateNSProgressApp com.example.gate.nsprogress
build_one opqueue GateOpQueueApp com.example.gate.opqueue
build_one invop GateInvOpApp com.example.gate.invop
build_one affine GateAffineApp com.example.gate.affine
build_one transformer GateTransformerApp com.example.gate.transformer
build_one lock GateLockApp com.example.gate.lock
build_one hashtable GateHashTableApp com.example.gate.hashtable
build_one pipe GatePipeApp com.example.gate.pipe
build_one datadetector GateDataDetectorApp com.example.gate.datadetector
build_one orthography GateOrthographyApp com.example.gate.orthography
build_one linguistictagger GateLinguisticTaggerApp com.example.gate.linguistictagger
build_one xmlparser GateXMLParserApp com.example.gate.xmlparser
build_one filewrapper GateFileWrapperApp com.example.gate.filewrapper
build_one stream GateStreamApp com.example.gate.stream
build_one cookie GateCookieApp com.example.gate.cookie
build_one host GateHostApp com.example.gate.host
build_one netservice GateNetServiceApp com.example.gate.netservice
build_one kvstore GateKVStoreApp com.example.gate.kvstore
build_one coordinator GateCoordinatorApp com.example.gate.coordinator
build_one itemprovider GateItemProviderApp com.example.gate.itemprovider
build_one filepromise GateFilePromiseApp com.example.gate.filepromise
build_one fileprovider GateFileProviderApp com.example.gate.fileprovider
build_one fileservice GateFileServiceApp com.example.gate.fileservice
build_one metadataquery GateMetadataQueryApp com.example.gate.metadataquery
build_one metadataitem GateMetadataItemApp com.example.gate.metadataitem
build_one metadatagroup GateMetadataGroupApp com.example.gate.metadatagroup
build_one notifyqueue GateNotifyQueueApp com.example.gate.notifyqueue
build_one extensionitem GateExtensionItemApp com.example.gate.extensionitem
build_one bgactivity GateBGActivityApp com.example.gate.bgactivity
build_one mdposition GateMDPositionApp com.example.gate.mdposition
build_one decimalhandler GateDecimalHandlerApp com.example.gate.decimalhandler
build_one exception GateExceptionApp com.example.gate.exception
build_one assertion GateAssertionApp com.example.gate.assertion
build_one processinfo GateProcessInfoApp com.example.gate.processinfo
build_one urlresponse GateURLResponseApp com.example.gate.urlresponse
build_one httpresponse GateHTTPResponseApp com.example.gate.httpresponse
build_one cachedresponse GateCachedResponseApp com.example.gate.cachedresponse
build_one credential GateCredentialApp com.example.gate.credential
build_one protectionspace GateProtectionSpaceApp com.example.gate.protectionspace
build_one authchallenge GateAuthChallengeApp com.example.gate.authchallenge
build_one credentialstorage GateCredentialStorageApp com.example.gate.credentialstorage
build_one urlcache GateURLCacheApp com.example.gate.urlcache
build_one websocketmessage GateWebSocketMessageApp com.example.gate.websocketmessage
build_one taskmetrics GateTaskMetricsApp com.example.gate.taskmetrics
build_one transactionmetrics GateTransactionMetricsApp com.example.gate.transactionmetrics
build_one sessionconfiguration GateSessionConfigurationApp com.example.gate.sessionconfiguration
build_one sessiontask GateSessionTaskApp com.example.gate.sessiontask
build_one urlsession GateURLSessionApp com.example.gate.urlsession
build_one urlprotocol GateURLProtocolApp com.example.gate.urlprotocol
build_one urlconnection GateURLConnectionApp com.example.gate.urlconnection
build_one urldownload GateURLDownloadApp com.example.gate.urldownload
build_one port GatePortApp com.example.gate.port
build_one bundleresourcerequest GateBundleResourceRequestApp com.example.gate.bundleresourcerequest
build_one fileversion GateFileVersionApp com.example.gate.fileversion
build_one machport GateMachPortApp com.example.gate.machport
build_one messageport GateMessagePortApp com.example.gate.messageport
build_one machbootstrap GateMachBootstrapApp com.example.gate.machbootstrap
build_one messageportnameserver GateMessagePortNameServerApp com.example.gate.messageportnameserver
build_one socketportnameserver GateSocketPortNameServerApp com.example.gate.socketportnameserver
build_one socketport GateSocketPortApp com.example.gate.socketport
build_one distributedlock GateDistributedLockApp com.example.gate.distributedlock
build_one portcoder GatePortCoderApp com.example.gate.portcoder
build_one distantobject GateDistantObjectApp com.example.gate.distantobject
build_one connection GateConnectionApp com.example.gate.connection
build_one protocolchecker GateProtocolCheckerApp com.example.gate.protocolchecker
build_one distantobjectrequest GateDistantObjectRequestApp com.example.gate.distantobjectrequest
build_one markdownparsingoptions GateMarkdownParsingOptionsApp com.example.gate.markdownparsingoptions
build_one classdescription GateClassDescriptionApp com.example.gate.classdescription
build_one scriptclassdescription GateScriptClassDescriptionApp com.example.gate.scriptclassdescription
build_one scriptcoercionhandler GateScriptCoercionHandlerApp com.example.gate.scriptcoercionhandler
build_one scriptcommand GateScriptCommandApp com.example.gate.scriptcommand
build_one scriptcommanddescription GateScriptCommandDescriptionApp com.example.gate.scriptcommanddescription
build_one scriptexecutioncontext GateScriptExecutionContextApp com.example.gate.scriptexecutioncontext
build_one scriptobjectspecifier GateScriptObjectSpecifierApp com.example.gate.scriptobjectspecifier
build_one scriptsuitereregistry GateScriptSuiteRegistryApp com.example.gate.scriptsuitereregistry
build_one scriptwhosetest GateScriptWhoseTestApp com.example.gate.scriptwhosetest
build_one logicaltest GateLogicalTestApp com.example.gate.logicaltest
build_one specifiertest GateSpecifierTestApp com.example.gate.specifiertest
build_one indexspecifier GateIndexSpecifierApp com.example.gate.indexspecifier
build_one namespecifier GateNameSpecifierApp com.example.gate.namespecifier
build_one propertyspecifier GatePropertySpecifierApp com.example.gate.propertyspecifier
build_one rangespecifier GateRangeSpecifierApp com.example.gate.rangespecifier
build_one uniqueidspecifier GateUniqueIDSpecifierApp com.example.gate.uniqueidspecifier
build_one relativespecifier GateRelativeSpecifierApp com.example.gate.relativespecifier
build_one whosespecifier GateWhoseSpecifierApp com.example.gate.whosespecifier
build_one middlespecifier GateMiddleSpecifierApp com.example.gate.middlespecifier
build_one positionalspecifier GatePositionalSpecifierApp com.example.gate.positionalspecifier
build_one countcommand GateCountCommandApp com.example.gate.countcommand
build_one existscommand GateExistsCommandApp com.example.gate.existscommand
build_one getcommand GateGetCommandApp com.example.gate.getcommand
build_one clonecommand GateCloneCommandApp com.example.gate.clonecommand
build_one deletecommand GateDeleteCommandApp com.example.gate.deletecommand
build_one movecommand GateMoveCommandApp com.example.gate.movecommand
build_one setcommand GateSetCommandApp com.example.gate.setcommand
build_one closecommand GateCloseCommandApp com.example.gate.closecommand
build_one createcommand GateCreateCommandApp com.example.gate.createcommand
build_one quitcommand GateQuitCommandApp com.example.gate.quitcommand
build_one randomspecifier GateRandomSpecifierApp com.example.gate.randomspecifier
build_one appleeventdescriptor GateAppleEventDescriptorApp com.example.gate.appleeventdescriptor
build_one appleeventmanager GateAppleEventManagerApp com.example.gate.appleeventmanager
build_one applescript GateAppleScriptApp com.example.gate.applescript
build_one calendardate GateCalendarDateApp com.example.gate.calendardate
build_one extensioncontext GateExtensionContextApp com.example.gate.extensioncontext
build_one garbagecollector GateGarbageCollectorApp com.example.gate.garbagecollector
build_one morphology GateMorphologyApp com.example.gate.morphology
build_one morphologycustompronoun GateMorphologyCustomPronounApp com.example.gate.morphologycustompronoun
build_one morphologypronoun GateMorphologyPronounApp com.example.gate.morphologypronoun
build_one presentationintent GatePresentationIntentApp com.example.gate.presentationintent
build_one proxy GateProxyApp com.example.gate.proxy
build_one urlhandle GateURLHandleApp com.example.gate.urlhandle
build_one usernotification GateUserNotificationApp com.example.gate.usernotification
build_one usernotificationaction GateUserNotificationActionApp com.example.gate.usernotificationaction
build_one unusernotificationcenter GateUNUserNotificationCenterApp com.example.gate.unusernotificationcenter
build_one xpccoder GateXPCCoderApp com.example.gate.xpccoder
build_one userscripttask GateUserScriptTaskApp com.example.gate.userscripttask
build_one userunixtask GateUserUnixTaskApp com.example.gate.userunixtask
build_one userapplescripttask GateUserAppleScriptTaskApp com.example.gate.userapplescripttask
build_one userautomatortask GateUserAutomatorTaskApp com.example.gate.userautomatortask
build_one spellserver GateSpellServerApp com.example.gate.spellserver
build_one inflectionrule GateInflectionRuleApp com.example.gate.inflectionrule
build_one inflectionruleexplicit GateInflectionRuleExplicitApp com.example.gate.inflectionruleexplicit
build_one termofaddress GateTermOfAddressApp com.example.gate.termofaddress
build_one localizednumberformatrule GateLocalizedNumberFormatRuleApp com.example.gate.localizednumberformatrule
build_one filesecurity GateFileSecurityApp com.example.gate.filesecurity
build_one keyvalueobservation GateKeyValueObservationApp com.example.gate.keyvalueobservation
build_one keyvaluesharedobserverssnapshot GateKeyValueSharedObserversSnapshotApp com.example.gate.keyvaluesharedobserverssnapshot
build_one purgeabledata GatePurgeableDataApp com.example.gate.purgeabledata
build_one xpclistenerendpoint GateXPCListenerEndpointApp com.example.gate.xpclistenerendpoint
build_one cubictimingparameters GateCubicTimingApp com.example.gate.cubictimingparameters
build_one springtimingparameters GateSpringTimingApp com.example.gate.springtimingparameters
build_one acceleration GateAccelerationApp com.example.gate.acceleration
build_one accelerometer GateAccelerometerApp com.example.gate.accelerometer
build_one screenmode GateScreenModeApp com.example.gate.screenmode
build_one dictationphrase GateDictationPhraseApp com.example.gate.dictationphrase
build_one lexiconentry GateLexiconEntryApp com.example.gate.lexiconentry
build_one stringdrawingcontext GateStringDrawingContextApp com.example.gate.stringdrawingcontext
build_one dataasset GateDataAssetApp com.example.gate.dataasset
build_one menuitem GateMenuItemApp com.example.gate.menuitem
build_one customrotor GateCustomRotorApp com.example.gate.customrotor
build_one barbuttongroup GateBarButtonGroupApp com.example.gate.barbuttongroup
build_one rotorresult GateRotorResultApp com.example.gate.rotorresult
build_one rotorpredicate GateRotorPredicateApp com.example.gate.rotorpredicate
build_one locationdescriptor GateLocationDescriptorApp com.example.gate.locationdescriptor
build_one barminimization GateBarMinimizationApp com.example.gate.barminimization
build_one activityitemsconfig GateActivityItemsConfigApp com.example.gate.activityitemsconfig
build_one barbuttonbadge GateBarButtonBadgeApp com.example.gate.barbuttonbadge
build_one bandselection GateBandSelectionApp com.example.gate.bandselection
build_one arrangementviewstate GateArrangementViewStateApp com.example.gate.arrangementviewstate
build_one calendarselection GateCalendarSelectionApp com.example.gate.calendarselection
build_one calendarviewdecoration GateCalendarViewDecorationApp com.example.gate.calendarviewdecoration
build_one canvasfeedback GateCanvasFeedbackApp com.example.gate.canvasfeedback
build_one cellaccessory GateCellAccessoryApp com.example.gate.cellaccessory
build_one listconfiguration GateListConfigurationApp com.example.gate.listconfiguration
build_one orthogonalscrolling GateOrthogonalScrollingApp com.example.gate.orthogonalscrolling
build_one cellregistration GateCellRegistrationApp com.example.gate.cellregistration
build_one compositionallayoutconfiguration GateCompositionalLayoutConfigurationApp com.example.gate.compositionallayoutconfiguration
build_one diffabledatasource GateDiffableDataSourceApp com.example.gate.diffabledatasource
build_one diffabledatasourcereference GateDiffableDataSourceReferenceApp com.example.gate.diffabledatasourcereference
build_one reorderinghandlers GateReorderingHandlersApp com.example.gate.reorderinghandlers
build_one sectionsnapshothandlers GateSectionSnapshotHandlersApp com.example.gate.sectionsnapshothandlers
build_one collectionviewplaceholder GateCollectionViewPlaceholderApp com.example.gate.collectionviewplaceholder
build_one supplementaryregistration GateSupplementaryRegistrationApp com.example.gate.supplementaryregistration
build_one collectionviewupdateitem GateCollectionViewUpdateItemApp com.example.gate.collectionviewupdateitem
build_one dropplaceholder GateDropPlaceholderApp com.example.gate.dropplaceholder
build_one dropproposal GateDropProposalApp com.example.gate.dropproposal
build_one flowlayoutinvalidation GateFlowLayoutInvalidationApp com.example.gate.flowlayoutinvalidation
build_one focusupdatecontext GateFocusUpdateContextApp com.example.gate.focusupdatecontext
build_one listcell GateListCellApp com.example.gate.listcell
build_one transitionlayout GateTransitionLayoutApp com.example.gate.transitionlayout
build_one collisionbehavior GateCollisionBehaviorApp com.example.gate.collisionbehavior
build_one coloreffect GateColorEffectApp com.example.gate.coloreffect
build_one colorpicker GateColorPickerApp com.example.gate.colorpicker
build_one gravitybehavior GateGravityBehaviorApp com.example.gate.gravitybehavior
build_one pushbehavior GatePushBehaviorApp com.example.gate.pushbehavior
build_one colorwell GateColorWellApp com.example.gate.colorwell
build_one commandalternate GateCommandAlternateApp com.example.gate.commandalternate
build_one contentunavailablebuttonproperties GateContentUnavailableButtonPropertiesApp com.example.gate.contentunavailablebuttonproperties
build_one contentunavailableconfiguration GateContentUnavailableConfigurationApp com.example.gate.contentunavailableconfiguration
build_one contentunavailableconfigurationstate GateContentUnavailableConfigurationStateApp com.example.gate.contentunavailableconfigurationstate
build_one contentunavailableimageproperties GateContentUnavailableImagePropertiesApp com.example.gate.contentunavailableimageproperties
build_one contentunavailabletextproperties GateContentUnavailableTextPropertiesApp com.example.gate.contentunavailabletextproperties
build_one contextmenuinteraction GateContextMenuInteractionApp com.example.gate.contextmenuinteraction
build_one contextmenusystem GateContextMenuSystemApp com.example.gate.contextmenusystem
build_one contextualaction GateContextualActionApp com.example.gate.contextualaction
build_one conversationcontext GateConversationContextApp com.example.gate.conversationcontext
build_one cornerconfiguration GateCornerConfigurationApp com.example.gate.cornerconfiguration
build_one cornerradius GateCornerRadiusApp com.example.gate.cornerradius
build_one documentproperties GateDocumentPropertiesApp com.example.gate.documentproperties
build_one documentviewcontroller GateDocumentViewControllerApp com.example.gate.documentviewcontroller
build_one dragpreview GateDragPreviewApp com.example.gate.dragpreview
build_one dragpreviewparameters GateDragPreviewParametersApp com.example.gate.dragpreviewparameters
build_one dragpreviewtarget GateDragPreviewTargetApp com.example.gate.dragpreviewtarget
build_one dynamicanimator GateDynamicAnimatorApp com.example.gate.dynamicanimator
build_one dynamicitembehavior GateDynamicItemBehaviorApp com.example.gate.dynamicitembehavior
build_one dynamicitemgroup GateDynamicItemGroupApp com.example.gate.dynamicitemgroup
build_one editmenuconfiguration GateEditMenuConfigurationApp com.example.gate.editmenuconfiguration
build_one eventattribution GateEventAttributionApp com.example.gate.eventattribution
build_one fieldbehavior GateFieldBehaviorApp com.example.gate.fieldbehavior
build_one focuseffect GateFocusEffectApp com.example.gate.focuseffect
build_one focushaloeffect GateFocusHaloEffectApp com.example.gate.focushaloeffect
build_one focusmovementhint GateFocusMovementHintApp com.example.gate.focusmovementhint
build_one hinge GateHingeApp com.example.gate.hinge
build_one hoverautomaticeffect GateHoverAutomaticEffectApp com.example.gate.hoverautomaticeffect
build_one hoverhighlighteffect GateHoverHighlightEffectApp com.example.gate.hoverhighlighteffect
build_one hoverlifteffect GateHoverLiftEffectApp com.example.gate.hoverlifteffect
build_one hoverstyle GateHoverStyleApp com.example.gate.hoverstyle
build_one hovereffectlayer GateHoverEffectLayerApp com.example.gate.hovereffectlayer
build_one pencilhoverpose GatePencilHoverPoseApp com.example.gate.pencilhoverpose
build_one focusguide GateFocusGuideApp com.example.gate.focusguide
build_one pointerhovereffect GatePointerHoverEffectApp com.example.gate.pointerhovereffect
build_one pointerhighlighteffect GatePointerHighlightEffectApp com.example.gate.pointerhighlighteffect
build_one pointerlifteffect GatePointerLiftEffectApp com.example.gate.pointerlifteffect
build_one pointershape GatePointerShapeApp com.example.gate.pointershape
build_one pointerstyle GatePointerStyleApp com.example.gate.pointerstyle
build_one popoverbackgroundview GatePopoverBackgroundViewApp com.example.gate.popoverbackgroundview
build_one popovercontroller GatePopoverControllerApp com.example.gate.popovercontroller
build_one pressesevent GatePressesEventApp com.example.gate.pressesevent
build_one previewaction GatePreviewActionApp com.example.gate.previewaction
build_one previewactiongroup GatePreviewActionGroupApp com.example.gate.previewactiongroup
build_one previewinteraction GatePreviewInteractionApp com.example.gate.previewinteraction
build_one printpagerenderer GatePrintPageRendererApp com.example.gate.printpagerenderer
build_one printpaper GatePrintPaperApp com.example.gate.printpaper
build_one printserviceextension GatePrintServiceExtensionApp com.example.gate.printserviceextension
build_one printer GatePrinterApp com.example.gate.printer
build_one printerdestination GatePrinterDestinationApp com.example.gate.printerdestination
build_one printerpickercontroller GatePrinterPickerControllerApp com.example.gate.printerpickercontroller
build_one region GateRegionApp com.example.gate.region
build_one resolvedshape GateResolvedShapeApp com.example.gate.resolvedshape
build_one sceneaccessory GateSceneAccessoryApp com.example.gate.sceneaccessory
build_one sceneaccessoryregistration GateSceneAccessoryRegistrationApp com.example.gate.sceneaccessoryregistration
build_one sceneactivationrequestoptions GateSceneActivationRequestOptionsApp com.example.gate.sceneactivationrequestoptions
build_one sceneclosureconfirmation GateSceneClosureConfirmationApp com.example.gate.sceneclosureconfirmation
build_one scenedestructioncondition GateSceneDestructionConditionApp com.example.gate.scenedestructioncondition
build_one scenedestructionrequestoptions GateSceneDestructionRequestOptionsApp com.example.gate.scenedestructionrequestoptions
build_one sceneopenexternalurloptions GateSceneOpenExternalURLOptionsApp com.example.gate.sceneopenexternalurloptions
build_one sceneopenurloptions GateSceneOpenURLOptionsApp com.example.gate.sceneopenurloptions
build_one scenesizerestrictions GateSceneSizeRestrictionsApp com.example.gate.scenesizerestrictions
build_one scenewindowingbehaviors GateSceneWindowingBehaviorsApp com.example.gate.scenewindowingbehaviors
build_one screenshotservice GateScreenshotServiceApp com.example.gate.screenshotservice
build_one scribbleinteraction GateScribbleInteractionApp com.example.gate.scribbleinteraction
build_one scrolledgeeffect GateScrollEdgeEffectApp com.example.gate.scrolledgeeffect
build_one scrolledgeelementcontainerinteraction GateScrollEdgeElementContainerInteractionApp com.example.gate.scrolledgeelementcontainerinteraction
build_one searchcontainerviewcontroller GateSearchContainerViewControllerApp com.example.gate.searchcontainerviewcontroller
build_one searchdisplaycontroller GateSearchDisplayControllerApp com.example.gate.searchdisplaycontroller
build_one searchsuggestionitem GateSearchSuggestionItemApp com.example.gate.searchsuggestionitem
build_one searchtab GateSearchTabApp com.example.gate.searchtab
build_one searchtextfield GateSearchTextFieldApp com.example.gate.searchtextfield
build_one searchtoken GateSearchTokenApp com.example.gate.searchtoken
build_one shadowproperties GateShadowPropertiesApp com.example.gate.shadowproperties
build_one shape GateShapeApp com.example.gate.shape
build_one shaperesolutioncontext GateShapeResolutionContextApp com.example.gate.shaperesolutioncontext
build_one slidertick GateSliderTickApp com.example.gate.slidertick
build_one slidertrackconfiguration GateSliderTrackConfigurationApp com.example.gate.slidertrackconfiguration
build_one smartreplysuggestion GateSmartReplySuggestionApp com.example.gate.smartreplysuggestion
build_one snapbehavior GateSnapBehaviorApp com.example.gate.snapbehavior
build_one splitarrangement GateSplitArrangementApp com.example.gate.splitarrangement
build_one splitarrangementdimension GateSplitArrangementDimensionApp com.example.gate.splitarrangementdimension
build_one splitarrangementdimensionrange GateSplitArrangementDimensionRangeApp com.example.gate.splitarrangementdimensionrange
build_one splitarrangementviewproperties GateSplitArrangementViewPropertiesApp com.example.gate.splitarrangementviewproperties
build_one springloadedinteraction GateSpringLoadedInteractionApp com.example.gate.springloadedinteraction
build_one standardtextcursorview GateStandardTextCursorViewApp com.example.gate.standardtextcursorview
build_one statusbarmanager GateStatusBarManagerApp com.example.gate.statusbarmanager
build_one storyboardpopoversegue GateStoryboardPopoverSegueApp com.example.gate.storyboardpopoversegue
build_one storyboardunwindseguesource GateStoryboardUnwindSegueSourceApp com.example.gate.storyboardunwindseguesource
build_one swipeactionsconfiguration GateSwipeActionsConfigurationApp com.example.gate.swipeactionsconfiguration
build_one symbolcontenttransition GateSymbolContentTransitionApp com.example.gate.symbolcontenttransition
build_one symboleffectcompletioncontext GateSymbolEffectCompletionContextApp com.example.gate.symboleffectcompletioncontext
build_one tabaccessory GateTabAccessoryApp com.example.gate.tabaccessory
build_one tabgroup GateTabGroupApp com.example.gate.tabgroup
build_one tabsidebaritem GateTabSidebarItemApp com.example.gate.tabsidebaritem
build_one tabsidebarscrolltarget GateTabSidebarScrollTargetApp com.example.gate.tabsidebarscrolltarget
build_one tableviewdiffabledatasource GateTableViewDiffableDataSourceApp com.example.gate.tableviewdiffabledatasource
build_one tableviewdiffabledatasourcereference GateTableViewDiffableDataSourceReferenceApp com.example.gate.tableviewdiffabledatasourcereference
build_one tableviewdropplaceholder GateTableViewDropPlaceholderApp com.example.gate.tableviewdropplaceholder
build_one tableviewdropproposal GateTableViewDropProposalApp com.example.gate.tableviewdropproposal
build_one tableviewfocusupdatecontext GateTableViewFocusUpdateContextApp com.example.gate.tableviewfocusupdatecontext
build_one tableviewplaceholder GateTableViewPlaceholderApp com.example.gate.tableviewplaceholder
build_one tableviewrowaction GateTableViewRowActionApp com.example.gate.tableviewrowaction
build_one targeteddragpreview GateTargetedDragPreviewApp com.example.gate.targeteddragpreview
build_one targetedpreview GateTargetedPreviewApp com.example.gate.targetedpreview
build_one textchecker GateTextCheckerApp com.example.gate.textchecker
build_one textcursordroppositionanimator GateTextCursorDropPositionAnimatorApp com.example.gate.textcursordroppositionanimator
build_one textcursorview GateTextCursorViewApp com.example.gate.textcursorview
build_one textdragpreviewrenderer GateTextDragPreviewRendererApp com.example.gate.textdragpreviewrenderer
build_one textdropproposal GateTextDropProposalApp com.example.gate.textdropproposal
build_one textformattingcoordinator GateTextFormattingCoordinatorApp com.example.gate.textformattingcoordinator
build_one textformattingviewcontroller GateTextFormattingViewControllerApp com.example.gate.textformattingviewcontroller
build_one textformattingviewcontrollerchangevalue GateTextFormattingViewControllerChangeValueApp com.example.gate.textformattingviewcontrollerchangevalue
build_one textformattingdescriptor GateTextFormattingDescriptorApp com.example.gate.textformattingdescriptor
build_one textformattingstyle GateTextFormattingStyleApp com.example.gate.textformattingstyle
build_one textinputassistantitem GateTextInputAssistantItemApp com.example.gate.textinputassistantitem
build_one textinputcontext GateTextInputContextApp com.example.gate.textinputcontext
build_one textinputmode GateTextInputModeApp com.example.gate.textinputmode
build_one textinputpasswordrules GateTextInputPasswordRulesApp com.example.gate.textinputpasswordrules
build_one textinteraction GateTextInteractionApp com.example.gate.textinteraction
build_one textitem GateTextItemApp com.example.gate.textitem
build_one textitemmenupreview GateTextItemMenuPreviewApp com.example.gate.textitemmenupreview
build_one textloupesession GateTextLoupeSessionApp com.example.gate.textloupesession
build_one textplaceholder GateTextPlaceholderApp com.example.gate.textplaceholder
build_one textsearchoptions GateTextSearchOptionsApp com.example.gate.textsearchoptions
build_one textsearchingfindsession GateTextSearchingFindSessionApp com.example.gate.textsearchingfindsession
build_one textselectiondisplayinteraction GateTextSelectionDisplayInteractionApp com.example.gate.textselectiondisplayinteraction
build_one titlebar GateTitlebarApp com.example.gate.titlebar
build_one tooltipconfiguration GateToolTipConfigurationApp com.example.gate.tooltipconfiguration
build_one tooltipinteraction GateToolTipInteractionApp com.example.gate.tooltipinteraction
build_one trackinglayoutguide GateTrackingLayoutGuideApp com.example.gate.trackinglayoutguide
build_one updateactionphase GateUpdateActionPhaseApp com.example.gate.updateactionphase
build_one updateinfo GateUpdateInfoApp com.example.gate.updateinfo
build_one updatelink GateUpdateLinkApp com.example.gate.updatelink
build_one uiusernotificationaction GateUIUserNotificationActionApp com.example.gate.uiusernotificationaction
build_one usernotificationcategory GateUserNotificationCategoryApp com.example.gate.usernotificationcategory
build_one usernotificationsettings GateUserNotificationSettingsApp com.example.gate.usernotificationsettings
build_one videoeditorcontroller GateVideoEditorControllerApp com.example.gate.videoeditorcontroller
build_one viewconfigurationstate GateViewConfigurationStateApp com.example.gate.viewconfigurationstate
build_one viewlayoutregion GateViewLayoutRegionApp com.example.gate.viewlayoutregion
build_one viewreservedregion GateViewReservedRegionApp com.example.gate.viewreservedregion
build_one viewreservedregionidentifier GateViewReservedRegionIdentifierApp com.example.gate.viewreservedregionidentifier
build_one viewreservedregionkind GateViewReservedRegionKindApp com.example.gate.viewreservedregionkind
build_one webview GateWebViewApp com.example.gate.webview
build_one windowsceneactivationaction GateWindowSceneActivationActionApp com.example.gate.windowsceneactivationaction
build_one windowsceneactivationconfiguration GateWindowSceneActivationConfigurationApp com.example.gate.windowsceneactivationconfiguration
build_one windowsceneactivationinteraction GateWindowSceneActivationInteractionApp com.example.gate.windowsceneactivationinteraction
build_one windowsceneactivationrequestoptions GateWindowSceneActivationRequestOptionsApp com.example.gate.windowsceneactivationrequestoptions
build_one windowscenedestructionrequestoptions GateWindowSceneDestructionRequestOptionsApp com.example.gate.windowscenedestructionrequestoptions
build_one windowscenedraginteraction GateWindowSceneDragInteractionApp com.example.gate.windowscenedraginteraction
build_one windowscenegeometry GateWindowSceneGeometryApp com.example.gate.windowscenegeometry
build_one windowscenegeometrypreferences GateWindowSceneGeometryPreferencesApp com.example.gate.windowscenegeometrypreferences
build_one windowscenegeometrypreferencesios GateWindowSceneGeometryPreferencesIOSApp com.example.gate.windowscenegeometrypreferencesios
build_one windowscenegeometrypreferencesmac GateWindowSceneGeometryPreferencesMacApp com.example.gate.windowscenegeometrypreferencesmac
build_one writingtoolscoordinator GateWritingToolsCoordinatorApp com.example.gate.writingtoolscoordinator
build_one uttype GateUTTypeApp com.example.gate.uttype arm64 "-framework UniformTypeIdentifiers"
build_one calendarnotificationtrigger GateCalendarNotificationTriggerApp com.example.gate.calendarnotificationtrigger arm64 "-framework UserNotifications"
build_one locationnotificationtrigger GateLocationNotificationTriggerApp com.example.gate.locationnotificationtrigger arm64 "-framework UserNotifications"
build_one mutablenotificationcontent GateMutableNotificationContentApp com.example.gate.mutablenotificationcontent arm64 "-framework UserNotifications"
build_one notification GateNotificationApp com.example.gate.notification arm64 "-framework UserNotifications"
build_one notificationaction GateNotificationActionApp com.example.gate.notificationaction arm64 "-framework UserNotifications"
build_one notificationactionicon GateNotificationActionIconApp com.example.gate.notificationactionicon arm64 "-framework UserNotifications"
build_one notificationattachment GateNotificationAttachmentApp com.example.gate.notificationattachment arm64 "-framework UserNotifications"
build_one notificationattributedmessagecontext GateNotificationAttributedMessageContextApp com.example.gate.notificationattributedmessagecontext arm64 "-framework UserNotifications"
build_one notificationcategory GateNotificationCategoryApp com.example.gate.notificationcategory arm64 "-framework UserNotifications"
build_one notificationrequest GateNotificationRequestApp com.example.gate.notificationrequest arm64 "-framework UserNotifications"
build_one notificationresponse GateNotificationResponseApp com.example.gate.notificationresponse arm64 "-framework UserNotifications"
build_one notificationserviceextension GateNotificationServiceExtensionApp com.example.gate.notificationserviceextension arm64 "-framework UserNotifications"
build_one notificationsettings GateNotificationSettingsApp com.example.gate.notificationsettings arm64 "-framework UserNotifications"
build_one notificationsound GateNotificationSoundApp com.example.gate.notificationsound arm64 "-framework UserNotifications"
build_one pushnotificationtrigger GatePushNotificationTriggerApp com.example.gate.pushnotificationtrigger arm64 "-framework UserNotifications"
build_one textinputnotificationaction GateTextInputNotificationActionApp com.example.gate.textinputnotificationaction arm64 "-framework UserNotifications"
build_one textinputnotificationresponse GateTextInputNotificationResponseApp com.example.gate.textinputnotificationresponse arm64 "-framework UserNotifications"
build_one timeintervalnotificationtrigger GateTimeIntervalNotificationTriggerApp com.example.gate.timeintervalnotificationtrigger arm64 "-framework UserNotifications"
build_one unusernotificationcenter GateUNUserNotificationCenterApp com.example.gate.unusernotificationcenter arm64 "-framework UserNotifications"
build_one accountapplicationprovider GateAccountApplicationProviderApp com.example.gate.accountapplicationprovider arm64 "-framework VideoSubscriberAccount"
build_one accountmanager GateAccountManagerApp com.example.gate.accountmanager arm64 "-framework VideoSubscriberAccount"
build_one accountmanagerresult GateAccountManagerResultApp com.example.gate.accountmanagerresult arm64 "-framework VideoSubscriberAccount"
build_one accountmetadata GateAccountMetadataApp com.example.gate.accountmetadata arm64 "-framework VideoSubscriberAccount"
build_one accountmetadatarequest GateAccountMetadataRequestApp com.example.gate.accountmetadatarequest arm64 "-framework VideoSubscriberAccount"
build_one accountproviderresponse GateAccountProviderResponseApp com.example.gate.accountproviderresponse arm64 "-framework VideoSubscriberAccount"
build_one applesubscription GateAppleSubscriptionApp com.example.gate.applesubscription arm64 "-framework VideoSubscriberAccount"
build_one vssubscription GateVSSubscriptionApp com.example.gate.vssubscription arm64 "-framework VideoSubscriberAccount"
build_one subscriptionregistrationcenter GateSubscriptionRegistrationCenterApp com.example.gate.subscriptionregistrationcenter arm64 "-framework VideoSubscriberAccount"
build_one vsuseraccount GateVSUserAccountApp com.example.gate.vsuseraccount arm64 "-framework VideoSubscriberAccount"
build_one vsuseraccountmanager GateVSUserAccountManagerApp com.example.gate.vsuseraccountmanager arm64 "-framework VideoSubscriberAccount"
build_one vncircle GateVNCircleApp com.example.gate.vncircle arm64 "-framework Vision"
build_one vncontour GateVNContourApp com.example.gate.vncontour arm64 "-framework Vision"
build_one vncoremlmodel GateVNCoreMLModelApp com.example.gate.vncoremlmodel arm64 "-framework Vision"
build_one vnfacelandmarkregion GateVNFaceLandmarkRegionApp com.example.gate.vnfacelandmarkregion arm64 "-framework Vision"
build_one vnfacelandmarks GateVNFaceLandmarksApp com.example.gate.vnfacelandmarks arm64 "-framework Vision"
build_one vngeometryutils GateVNGeometryUtilsApp com.example.gate.vngeometryutils arm64 "-framework Vision"
build_one vnimagerequesthandler GateVNImageRequestHandlerApp com.example.gate.vnimagerequesthandler arm64 "-framework Vision"
build_one vnobservation GateVNObservationApp com.example.gate.vnobservation arm64 "-framework Vision"
build_one vnpoint GateVNPointApp com.example.gate.vnpoint arm64 "-framework Vision"
build_one vnrecognizedtext GateVNRecognizedTextApp com.example.gate.vnrecognizedtext arm64 "-framework Vision"
build_one vnrequest GateVNRequestApp com.example.gate.vnrequest arm64 "-framework Vision"
build_one vnsequencerequesthandler GateVNSequenceRequestHandlerApp com.example.gate.vnsequencerequesthandler arm64 "-framework Vision"
build_one vnvector GateVNVectorApp com.example.gate.vnvector arm64 "-framework Vision"
build_one vnvideoprocessor GateVNVideoProcessorApp com.example.gate.vnvideoprocessor arm64 "-framework Vision"
build_one vnvideoprocessorcadence GateVNVideoProcessorCadenceApp com.example.gate.vnvideoprocessorcadence arm64 "-framework Vision"
build_one vnvideoprocessorrequestprocessingoptions GateVNVideoProcessorRequestProcessingOptionsApp com.example.gate.vnvideoprocessorrequestprocessingoptions arm64 "-framework Vision"
build_one vndocumentcamerascan GateVNDocumentCameraScanApp com.example.gate.vndocumentcamerascan arm64 "-framework VisionKit"
build_one wcsession GateWCSessionApp com.example.gate.wcsession arm64 "-framework WatchConnectivity"
build_one wcsessionfile GateWCSessionFileApp com.example.gate.wcsessionfile arm64 "-framework WatchConnectivity"
build_one wcsessionfiletransfer GateWCSessionFileTransferApp com.example.gate.wcsessionfiletransfer arm64 "-framework WatchConnectivity"
build_one wcsessionuserinfotransfer GateWCSessionUserInfoTransferApp com.example.gate.wcsessionuserinfotransfer arm64 "-framework WatchConnectivity"
build_one wkcontentrulelist GateWKContentRuleListApp com.example.gate.wkcontentrulelist arm64 "-framework WebKit"
build_one wkcontentruleliststore GateWKContentRuleListStoreApp com.example.gate.wkcontentruleliststore arm64 "-framework WebKit"
build_one wkcontentworld GateWKContentWorldApp com.example.gate.wkcontentworld arm64 "-framework WebKit"
build_one wkcontextmenuelementinfo GateWKContextMenuElementInfoApp com.example.gate.wkcontextmenuelementinfo arm64 "-framework WebKit"
build_one wkdomnodesnapshot GateWKDOMNodeSnapshotApp com.example.gate.wkdomnodesnapshot arm64 "-framework WebKit"
build_one wkdownload GateWKDownloadApp com.example.gate.wkdownload arm64 "-framework WebKit"
build_one wkfindconfiguration GateWKFindConfigurationApp com.example.gate.wkfindconfiguration arm64 "-framework WebKit"
build_one wkfindresult GateWKFindResultApp com.example.gate.wkfindresult arm64 "-framework WebKit"
build_one wkforminfo GateWKFormInfoApp com.example.gate.wkforminfo arm64 "-framework WebKit"
build_one wkframeinfo GateWKFrameInfoApp com.example.gate.wkframeinfo arm64 "-framework WebKit"
build_one vnpoint3d GateVNPoint3DApp com.example.gate.vnpoint3d arm64 "-framework Vision"
build_one vnrecognizedpoint3d GateVNRecognizedPoint3DApp com.example.gate.vnrecognizedpoint3d arm64 "-framework Vision"
build_one wkhttpcookiestore GateWKHTTPCookieStoreApp com.example.gate.wkhttpcookiestore arm64 "-framework WebKit"
build_one wkimmersiveenvironment GateWKImmersiveEnvironmentApp com.example.gate.wkimmersiveenvironment arm64 "-framework WebKit"
build_one wkjshandle GateWKJSHandleApp com.example.gate.wkjshandle arm64 "-framework WebKit"
build_one wknavigationaction GateWKNavigationActionApp com.example.gate.wknavigationaction arm64 "-framework WebKit"
build_one wknavigationresponse GateWKNavigationResponseApp com.example.gate.wknavigationresponse arm64 "-framework WebKit"
build_one wkopenpanelparameters GateWKOpenPanelParametersApp com.example.gate.wkopenpanelparameters arm64 "-framework WebKit"
build_one wkpdfconfiguration GateWKPDFConfigurationApp com.example.gate.wkpdfconfiguration arm64 "-framework WebKit"
build_one wkpreviewelementinfo GateWKPreviewElementInfoApp com.example.gate.wkpreviewelementinfo arm64 "-framework WebKit"
build_one wkscriptmessage GateWKScriptMessageApp com.example.gate.wkscriptmessage arm64 "-framework WebKit"
build_one wksecurityorigin GateWKSecurityOriginApp com.example.gate.wksecurityorigin arm64 "-framework WebKit"
build_one wksnapshotconfiguration GateWKSnapshotConfigurationApp com.example.gate.wksnapshotconfiguration arm64 "-framework WebKit"
build_one wkwebextension GateWKWebExtensionApp com.example.gate.wkwebextension arm64 "-framework WebKit"
build_one wkwebextensioncontext GateWKWebExtensionContextApp com.example.gate.wkwebextensioncontext arm64 "-framework WebKit"
build_one wkwebextensioncontroller GateWKWebExtensionControllerApp com.example.gate.wkwebextensioncontroller arm64 "-framework WebKit"
build_one wkwebsitedatarecord GateWKWebsiteDataRecordApp com.example.gate.wkwebsitedatarecord arm64 "-framework WebKit"
build_one wkwindowfeatures GateWKWindowFeaturesApp com.example.gate.wkwindowfeatures arm64 "-framework WebKit"
build_one webarchive GateWebArchiveApp com.example.gate.webarchive arm64 "-framework WebKit"
build_one webbackforwardlist GateWebBackForwardListApp com.example.gate.webbackforwardlist arm64 "-framework WebKit"
build_one webdatasource GateWebDataSourceApp com.example.gate.webdatasource arm64 "-framework WebKit"
build_one webframe GateWebFrameApp com.example.gate.webframe arm64 "-framework WebKit"
build_one webhistory GateWebHistoryApp com.example.gate.webhistory arm64 "-framework WebKit"
build_one webhistoryitem GateWebHistoryItemApp com.example.gate.webhistoryitem arm64 "-framework WebKit"
build_one webpreferences GateWebPreferencesApp com.example.gate.webpreferences arm64 "-framework WebKit"
build_one webresource GateWebResourceApp com.example.gate.webresource arm64 "-framework WebKit"
build_one webscriptobject GateWebScriptObjectApp com.example.gate.webscriptobject arm64 "-framework WebKit"
build_one webundefined GateWebUndefinedApp com.example.gate.webundefined arm64 "-framework WebKit"
build_one xctapplicationlaunchmetric GateXCTApplicationLaunchMetricApp com.example.gate.xctapplicationlaunchmetric arm64 "-framework XCTest"
build_one xctattachment GateXCTAttachmentApp com.example.gate.xctattachment arm64 "-framework XCTest"
build_one xctcpumetric GateXCTCPUMetricApp com.example.gate.xctcpumetric arm64 "-framework XCTest"
build_one xctcontext GateXCTContextApp com.example.gate.xctcontext arm64 "-framework XCTest"
build_one xctexpectedfailure GateXCTExpectedFailureApp com.example.gate.xctexpectedfailure arm64 "-framework XCTest"
build_one xcthitchmetric GateXCTHitchMetricApp com.example.gate.xcthitchmetric arm64 "-framework XCTest"
build_one xctissuereference GateXCTIssueReferenceApp com.example.gate.xctissuereference arm64 "-framework XCTest"
build_one xctmeasureoptions GateXCTMeasureOptionsApp com.example.gate.xctmeasureoptions arm64 "-framework XCTest"
build_one xctmemorymetric GateXCTMemoryMetricApp com.example.gate.xctmemorymetric arm64 "-framework XCTest"
build_one xctossignpostmetric GateXCTOSSignpostMetricApp com.example.gate.xctossignpostmetric arm64 "-framework XCTest"
build_one xctperformancemeasurement GateXCTPerformanceMeasurementApp com.example.gate.xctperformancemeasurement arm64 "-framework XCTest"
build_one xctperformancemeasurementtimestamp GateXCTPerformanceMeasurementTimestampApp com.example.gate.xctperformancemeasurementtimestamp arm64 "-framework XCTest"
build_one xctsourcecodecontext GateXCTSourceCodeContextApp com.example.gate.xctsourcecodecontext arm64 "-framework XCTest"
build_one xctsourcecodeframe GateXCTSourceCodeFrameApp com.example.gate.xctsourcecodeframe arm64 "-framework XCTest"
build_one xctsourcecodelocation GateXCTSourceCodeLocationApp com.example.gate.xctsourcecodelocation arm64 "-framework XCTest"
build_one xctsourcecodesymbolinfo GateXCTSourceCodeSymbolInfoApp com.example.gate.xctsourcecodesymbolinfo arm64 "-framework XCTest"
build_one xctwaiter GateXCTWaiterApp com.example.gate.xctwaiter arm64 "-framework XCTest"
build_one xctest GateXCTestApp com.example.gate.xctest arm64 "-framework XCTest"
build_one xctestexpectation GateXCTestExpectationApp com.example.gate.xctestexpectation arm64 "-framework XCTest"
build_one xctestobservationcenter GateXCTestObservationCenterApp com.example.gate.xctestobservationcenter arm64 "-framework XCTest"
build_one xctestobserver GateXCTestObserverApp com.example.gate.xctestobserver arm64 "-framework XCTest"
build_one xctestprobe GateXCTestProbeApp com.example.gate.xctestprobe arm64 "-framework XCTest"
build_one xctstoragemetric GateXCTStorageMetricApp com.example.gate.xctstoragemetric arm64 "-framework XCTest"
build_one xctestrun GateXCTestRunApp com.example.gate.xctestrun arm64 "-framework XCTest"
build_one adclient GateADClientApp com.example.gate.adclient arm64 "-framework iAd"
build_one oslog GateOSLogApp com.example.gate.oslog arm64 "-framework os"
build_one osobject GateOSObjectApp com.example.gate.osobject arm64 "-framework os"
build_one aranchor GateARAnchorApp com.example.gate.aranchor arm64 "-framework ARKit"
build_one arbody2d GateARBody2DApp com.example.gate.arbody2d arm64 "-framework ARKit"
build_one arcamera GateARCameraApp com.example.gate.arcamera arm64 "-framework ARKit"
build_one arcollaborationdata GateARCollaborationDataApp com.example.gate.arcollaborationdata arm64 "-framework ARKit"
build_one arconfiguration GateARConfigurationApp com.example.gate.arconfiguration arm64 "-framework ARKit"
build_one ardepthdata GateARDepthDataApp com.example.gate.ardepthdata arm64 "-framework ARKit"
build_one arfacegeometry GateARFaceGeometryApp com.example.gate.arfacegeometry arm64 "-framework ARKit"
build_one arframe GateARFrameApp com.example.gate.arframe arm64 "-framework ARKit"
build_one argeotrackingstatus GateARGeoTrackingStatusApp com.example.gate.argeotrackingstatus arm64 "-framework ARKit"
build_one argeometryelement GateARGeometryElementApp com.example.gate.argeometryelement arm64 "-framework ARKit"
build_one argeometrysource GateARGeometrySourceApp com.example.gate.argeometrysource arm64 "-framework ARKit"
build_one arhittestresult GateARHitTestResultApp com.example.gate.arhittestresult arm64 "-framework ARKit"
build_one arlightestimate GateARLightEstimateApp com.example.gate.arlightestimate arm64 "-framework ARKit"
build_one armattegenerator GateARMatteGeneratorApp com.example.gate.armattegenerator arm64 "-framework ARKit"
build_one armeshgeometry GateARMeshGeometryApp com.example.gate.armeshgeometry arm64 "-framework ARKit"
build_one arplaneextent GateARPlaneExtentApp com.example.gate.arplaneextent arm64 "-framework ARKit"
build_one arplanegeometry GateARPlaneGeometryApp com.example.gate.arplanegeometry arm64 "-framework ARKit"
build_one arpointcloud GateARPointCloudApp com.example.gate.arpointcloud arm64 "-framework ARKit"
build_one arquicklookpreviewitem GateARQuickLookPreviewItemApp com.example.gate.arquicklookpreviewitem arm64 "-framework ARKit"
build_one arraycastquery GateARRaycastQueryApp com.example.gate.arraycastquery arm64 "-framework ARKit"
build_one arraycastresult GateARRaycastResultApp com.example.gate.arraycastresult arm64 "-framework ARKit"
build_one arreferenceimage GateARReferenceImageApp com.example.gate.arreferenceimage arm64 "-framework ARKit"
build_one arreferenceobject GateARReferenceObjectApp com.example.gate.arreferenceobject arm64 "-framework ARKit"
build_one arsession GateARSessionApp com.example.gate.arsession arm64 "-framework ARKit"
build_one arskeleton GateARSkeletonApp com.example.gate.arskeleton arm64 "-framework ARKit"
build_one arskeletondefinition GateARSkeletonDefinitionApp com.example.gate.arskeletondefinition arm64 "-framework ARKit"
build_one artrackedraycast GateARTrackedRaycastApp com.example.gate.artrackedraycast arm64 "-framework ARKit"
build_one arvideoformat GateARVideoFormatApp com.example.gate.arvideoformat arm64 "-framework ARKit"
build_one arworldmap GateARWorldMapApp com.example.gate.arworldmap arm64 "-framework ARKit"
build_one avaudioapplication GateAVAudioApplicationApp com.example.gate.avaudioapplication arm64 "-framework AVFAudio"
build_one avaudiobuffer GateAVAudioBufferApp com.example.gate.avaudiobuffer arm64 "-framework AVFAudio"
build_one avaudiochannellayout GateAVAudioChannelLayoutApp com.example.gate.avaudiochannellayout arm64 "-framework AVFAudio"
build_one avaudioconnectionpoint GateAVAudioConnectionPointApp com.example.gate.avaudioconnectionpoint arm64 "-framework AVFAudio"
build_one avaudioconverter GateAVAudioConverterApp com.example.gate.avaudioconverter arm64 "-framework AVFAudio"
build_one avaudioenvironmentdistanceattenuationparameters GateAVAudioEnvironmentDistanceAttenuationParametersApp com.example.gate.avaudioenvironmentdistanceattenuationparameters arm64 "-framework AVFAudio"
build_one avaudioenvironmentreverbparameters GateAVAudioEnvironmentReverbParametersApp com.example.gate.avaudioenvironmentreverbparameters arm64 "-framework AVFAudio"
build_one avaudiofile GateAVAudioFileApp com.example.gate.avaudiofile arm64 "-framework AVFAudio"
build_one avaudioformat GateAVAudioFormatApp com.example.gate.avaudioformat arm64 "-framework AVFAudio"
build_one avaudiomixingdestination GateAVAudioMixingDestinationApp com.example.gate.avaudiomixingdestination arm64 "-framework AVFAudio"
build_one avaudionode GateAVAudioNodeApp com.example.gate.avaudionode arm64 "-framework AVFAudio"
build_one avaudiorecorder GateAVAudioRecorderApp com.example.gate.avaudiorecorder arm64 "-framework AVFAudio"
build_one avaudioroutingarbiter GateAVAudioRoutingArbiterApp com.example.gate.avaudioroutingarbiter arm64 "-framework AVFAudio"
build_one avaudiosequencer GateAVAudioSequencerApp com.example.gate.avaudiosequencer arm64 "-framework AVFAudio"
build_one avaudiosessioncapability GateAVAudioSessionCapabilityApp com.example.gate.avaudiosessioncapability arm64 "-framework AVFAudio"
build_one avaudiosessionchanneldescription GateAVAudioSessionChannelDescriptionApp com.example.gate.avaudiosessionchanneldescription arm64 "-framework AVFAudio"
build_one avaudiosessiondatasourcedescription GateAVAudioSessionDataSourceDescriptionApp com.example.gate.avaudiosessiondatasourcedescription arm64 "-framework AVFAudio"
build_one avaudiosessionportdescription GateAVAudioSessionPortDescriptionApp com.example.gate.avaudiosessionportdescription arm64 "-framework AVFAudio"
build_one avaudiosessionportextensionbluetoothmicrophone GateAVAudioSessionPortExtensionBluetoothMicrophoneApp com.example.gate.avaudiosessionportextensionbluetoothmicrophone arm64 "-framework AVFAudio"
build_one avaudiosessionroutedescription GateAVAudioSessionRouteDescriptionApp com.example.gate.avaudiosessionroutedescription arm64 "-framework AVFAudio"
build_one avaudiotime GateAVAudioTimeApp com.example.gate.avaudiotime arm64 "-framework AVFAudio"
build_one avaudiounitcomponent GateAVAudioUnitComponentApp com.example.gate.avaudiounitcomponent arm64 "-framework AVFAudio"
build_one avaudiounitcomponentmanager GateAVAudioUnitComponentManagerApp com.example.gate.avaudiounitcomponentmanager arm64 "-framework AVFAudio"
build_one avaudiouniteqfilterparameters GateAVAudioUnitEQFilterParametersApp com.example.gate.avaudiouniteqfilterparameters arm64 "-framework AVFAudio"
build_one avmidiplayer GateAVMIDIPlayerApp com.example.gate.avmidiplayer arm64 "-framework AVFAudio"
build_one avmusicevent GateAVMusicEventApp com.example.gate.avmusicevent arm64 "-framework AVFAudio"
build_one avmusictrack GateAVMusicTrackApp com.example.gate.avmusictrack arm64 "-framework AVFAudio"
build_one avspeechsynthesismarker GateAVSpeechSynthesisMarkerApp com.example.gate.avspeechsynthesismarker arm64 "-framework AVFAudio"
build_one avspeechsynthesisproviderrequest GateAVSpeechSynthesisProviderRequestApp com.example.gate.avspeechsynthesisproviderrequest arm64 "-framework AVFAudio"
build_one avspeechsynthesisprovidervoice GateAVSpeechSynthesisProviderVoiceApp com.example.gate.avspeechsynthesisprovidervoice arm64 "-framework AVFAudio"
build_one avassetcache GateAVAssetCacheApp com.example.gate.avassetcache arm64 "-framework AVFoundation"
build_one avassetdownloadconfiguration GateAVAssetDownloadConfigurationApp com.example.gate.avassetdownloadconfiguration arm64 "-framework AVFoundation"
build_one avassetdownloadcontentconfiguration GateAVAssetDownloadContentConfigurationApp com.example.gate.avassetdownloadcontentconfiguration arm64 "-framework AVFoundation"
build_one avassetdownloadstoragemanagementpolicy GateAVAssetDownloadStorageManagementPolicyApp com.example.gate.avassetdownloadstoragemanagementpolicy arm64 "-framework AVFoundation"
build_one avassetdownloadstoragemanager GateAVAssetDownloadStorageManagerApp com.example.gate.avassetdownloadstoragemanager arm64 "-framework AVFoundation"
build_one avassetexportsessionresumptionstate GateAVAssetExportSessionResumptionStateApp com.example.gate.avassetexportsessionresumptionstate arm64 "-framework AVFoundation"
build_one avassetimagegenerator GateAVAssetImageGeneratorApp com.example.gate.avassetimagegenerator arm64 "-framework AVFoundation"
build_one avassetplaybackassistant GateAVAssetPlaybackAssistantApp com.example.gate.avassetplaybackassistant arm64 "-framework AVFoundation"
build_one avassetreaderoutput GateAVAssetReaderOutputApp com.example.gate.avassetreaderoutput arm64 "-framework AVFoundation"
build_one avassetreaderoutputcaptionadaptor GateAVAssetReaderOutputCaptionAdaptorApp com.example.gate.avassetreaderoutputcaptionadaptor arm64 "-framework AVFoundation"
build_one avassetreaderoutputmetadataadaptor GateAVAssetReaderOutputMetadataAdaptorApp com.example.gate.avassetreaderoutputmetadataadaptor arm64 "-framework AVFoundation"
build_one avassetresourceloader GateAVAssetResourceLoaderApp com.example.gate.avassetresourceloader arm64 "-framework AVFoundation"
build_one avassetresourceloadingcontentinformationrequest GateAVAssetResourceLoadingContentInformationRequestApp com.example.gate.avassetresourceloadingcontentinformationrequest arm64 "-framework AVFoundation"
build_one avassetresourceloadingdatarequest GateAVAssetResourceLoadingDataRequestApp com.example.gate.avassetresourceloadingdatarequest arm64 "-framework AVFoundation"
build_one avassetresourceloadingrequest GateAVAssetResourceLoadingRequestApp com.example.gate.avassetresourceloadingrequest arm64 "-framework AVFoundation"
build_one avassetresourceloadingrequestor GateAVAssetResourceLoadingRequestorApp com.example.gate.avassetresourceloadingrequestor arm64 "-framework AVFoundation"
build_one avassetsegmentreport GateAVAssetSegmentReportApp com.example.gate.avassetsegmentreport arm64 "-framework AVFoundation"
build_one avassetsegmentreportsampleinformation GateAVAssetSegmentReportSampleInformationApp com.example.gate.avassetsegmentreportsampleinformation arm64 "-framework AVFoundation"
build_one avassetsegmenttrackreport GateAVAssetSegmentTrackReportApp com.example.gate.avassetsegmenttrackreport arm64 "-framework AVFoundation"
build_one avassettrackgroup GateAVAssetTrackGroupApp com.example.gate.avassettrackgroup arm64 "-framework AVFoundation"
build_one avassettrackplan GateAVAssetTrackPlanApp com.example.gate.avassettrackplan arm64 "-framework AVFoundation"
build_one avassettracksegment GateAVAssetTrackSegmentApp com.example.gate.avassettracksegment arm64 "-framework AVFoundation"
build_one avassetvariant GateAVAssetVariantApp com.example.gate.avassetvariant arm64 "-framework AVFoundation"
build_one avassetvariantaudioattributes GateAVAssetVariantAudioAttributesApp com.example.gate.avassetvariantaudioattributes arm64 "-framework AVFoundation"
build_one avassetvariantaudiorenditionspecificattributes GateAVAssetVariantAudioRenditionSpecificAttributesApp com.example.gate.avassetvariantaudiorenditionspecificattributes arm64 "-framework AVFoundation"
build_one avassetvariantqualifier GateAVAssetVariantQualifierApp com.example.gate.avassetvariantqualifier arm64 "-framework AVFoundation"
build_one avassetvariantvideoattributes GateAVAssetVariantVideoAttributesApp com.example.gate.avassetvariantvideoattributes arm64 "-framework AVFoundation"
build_one avassetwriterinput GateAVAssetWriterInputApp com.example.gate.avassetwriterinput arm64 "-framework AVFoundation"
build_one avassetwriterinputcaptionadaptor GateAVAssetWriterInputCaptionAdaptorApp com.example.gate.avassetwriterinputcaptionadaptor arm64 "-framework AVFoundation"
build_one avassetwriterinputmetadataadaptor GateAVAssetWriterInputMetadataAdaptorApp com.example.gate.avassetwriterinputmetadataadaptor arm64 "-framework AVFoundation"
build_one avassetwriterinputpassdescription GateAVAssetWriterInputPassDescriptionApp com.example.gate.avassetwriterinputpassdescription arm64 "-framework AVFoundation"
build_one avassetwriterinputpixelbufferadaptor GateAVAssetWriterInputPixelBufferAdaptorApp com.example.gate.avassetwriterinputpixelbufferadaptor arm64 "-framework AVFoundation"
build_one avassetwriterinputtaggedpixelbuffergroupadaptor GateAVAssetWriterInputTaggedPixelBufferGroupAdaptorApp com.example.gate.avassetwriterinputtaggedpixelbuffergroupadaptor arm64 "-framework AVFoundation"
build_one avassetwritingplanner GateAVAssetWritingPlannerApp com.example.gate.avassetwritingplanner arm64 "-framework AVFoundation"
build_one avassetwritingplannerprogress GateAVAssetWritingPlannerProgressApp com.example.gate.avassetwritingplannerprogress arm64 "-framework AVFoundation"
build_one avasynchronousciimagefilteringrequest GateAVAsynchronousCIImageFilteringRequestApp com.example.gate.avasynchronousciimagefilteringrequest arm64 "-framework AVFoundation"
build_one avasynchronousvideocompositionrequest GateAVAsynchronousVideoCompositionRequestApp com.example.gate.avasynchronousvideocompositionrequest arm64 "-framework AVFoundation"
build_one avaudiomix GateAVAudioMixApp com.example.gate.avaudiomix arm64 "-framework AVFoundation"
build_one avaudiomixinputparameters GateAVAudioMixInputParametersApp com.example.gate.avaudiomixinputparameters arm64 "-framework AVFoundation"
build_one avcameracalibrationdata GateAVCameraCalibrationDataApp com.example.gate.avcameracalibrationdata arm64 "-framework AVFoundation"
build_one avcaption GateAVCaptionApp com.example.gate.avcaption arm64 "-framework AVFoundation"
build_one avcaptionconversionadjustment GateAVCaptionConversionAdjustmentApp com.example.gate.avcaptionconversionadjustment arm64 "-framework AVFoundation"
build_one avcaptionconversionvalidator GateAVCaptionConversionValidatorApp com.example.gate.avcaptionconversionvalidator arm64 "-framework AVFoundation"
build_one avcaptionconversionwarning GateAVCaptionConversionWarningApp com.example.gate.avcaptionconversionwarning arm64 "-framework AVFoundation"
build_one avcaptionformatconformer GateAVCaptionFormatConformerApp com.example.gate.avcaptionformatconformer arm64 "-framework AVFoundation"
build_one avcaptiongroup GateAVCaptionGroupApp com.example.gate.avcaptiongroup arm64 "-framework AVFoundation"
build_one avcaptiongrouper GateAVCaptionGrouperApp com.example.gate.avcaptiongrouper arm64 "-framework AVFoundation"
build_one avcaptionregion GateAVCaptionRegionApp com.example.gate.avcaptionregion arm64 "-framework AVFoundation"
build_one avcaptionrenderer GateAVCaptionRendererApp com.example.gate.avcaptionrenderer arm64 "-framework AVFoundation"
build_one avcaptureancillarydataencoder GateAVCaptureAncillaryDataEncoderApp com.example.gate.avcaptureancillarydataencoder arm64 "-framework AVFoundation"
build_one avcaptureaudiochannel GateAVCaptureAudioChannelApp com.example.gate.avcaptureaudiochannel arm64 "-framework AVFoundation"
build_one avcapturebracketedstillimagesettings GateAVCaptureBracketedStillImageSettingsApp com.example.gate.avcapturebracketedstillimagesettings arm64 "-framework AVFoundation"
build_one avcaptureconnection GateAVCaptureConnectionApp com.example.gate.avcaptureconnection arm64 "-framework AVFoundation"
build_one avcapturecontrol GateAVCaptureControlApp com.example.gate.avcapturecontrol arm64 "-framework AVFoundation"
build_one avcapturedataoutputsynchronizer GateAVCaptureDataOutputSynchronizerApp com.example.gate.avcapturedataoutputsynchronizer arm64 "-framework AVFoundation"
build_one avcapturedeskviewapplication GateAVCaptureDeskViewApplicationApp com.example.gate.avcapturedeskviewapplication arm64 "-framework AVFoundation"
build_one avcapturedeskviewapplicationlaunchconfiguration GateAVCaptureDeskViewApplicationLaunchConfigurationApp com.example.gate.avcapturedeskviewapplicationlaunchconfiguration arm64 "-framework AVFoundation"
build_one avcapturedevice GateAVCaptureDeviceApp com.example.gate.avcapturedevice arm64 "-framework AVFoundation"
build_one avcapturedevicediscoverysession GateAVCaptureDeviceDiscoverySessionApp com.example.gate.avcapturedevicediscoverysession arm64 "-framework AVFoundation"
build_one avcapturedeviceformat GateAVCaptureDeviceFormatApp com.example.gate.avcapturedeviceformat arm64 "-framework AVFoundation"
build_one avcapturedeviceinputsource GateAVCaptureDeviceInputSourceApp com.example.gate.avcapturedeviceinputsource arm64 "-framework AVFoundation"
build_one avcaptureexternaldisplayconfiguration GateAVCaptureExternalDisplayConfigurationApp com.example.gate.avcaptureexternaldisplayconfiguration arm64 "-framework AVFoundation"
build_one avcaptureexternaldisplayconfigurator GateAVCaptureExternalDisplayConfiguratorApp com.example.gate.avcaptureexternaldisplayconfigurator arm64 "-framework AVFoundation"
build_one avcaptureframing GateAVCaptureFramingApp com.example.gate.avcaptureframing arm64 "-framework AVFoundation"
build_one avcaptureinput GateAVCaptureInputApp com.example.gate.avcaptureinput arm64 "-framework AVFoundation"
build_one avcaptureinputport GateAVCaptureInputPortApp com.example.gate.avcaptureinputport arm64 "-framework AVFoundation"
build_one avcaptureoutput GateAVCaptureOutputApp com.example.gate.avcaptureoutput arm64 "-framework AVFoundation"
build_one avcapturephoto GateAVCapturePhotoApp com.example.gate.avcapturephoto arm64 "-framework AVFoundation"
build_one avcapturephotooutputreadinesscoordinator GateAVCapturePhotoOutputReadinessCoordinatorApp com.example.gate.avcapturephotooutputreadinesscoordinator arm64 "-framework AVFoundation"
build_one avcapturephotosettings GateAVCapturePhotoSettingsApp com.example.gate.avcapturephotosettings arm64 "-framework AVFoundation"
build_one avcapturereactioneffectstate GateAVCaptureReactionEffectStateApp com.example.gate.avcapturereactioneffectstate arm64 "-framework AVFoundation"
build_one avcaptureresolvedphotosettings GateAVCaptureResolvedPhotoSettingsApp com.example.gate.avcaptureresolvedphotosettings arm64 "-framework AVFoundation"
build_one avcapturesession GateAVCaptureSessionApp com.example.gate.avcapturesession arm64 "-framework AVFoundation"
build_one avcapturesmartframingmonitor GateAVCaptureSmartFramingMonitorApp com.example.gate.avcapturesmartframingmonitor arm64 "-framework AVFoundation"
build_one avcapturespatialaudiometadatasamplegenerator GateAVCaptureSpatialAudioMetadataSampleGeneratorApp com.example.gate.avcapturespatialaudiometadatasamplegenerator arm64 "-framework AVFoundation"
build_one avcapturesynchronizeddata GateAVCaptureSynchronizedDataApp com.example.gate.avcapturesynchronizeddata arm64 "-framework AVFoundation"
build_one avcapturesynchronizeddatacollection GateAVCaptureSynchronizedDataCollectionApp com.example.gate.avcapturesynchronizeddatacollection arm64 "-framework AVFoundation"
build_one avcapturesystempressurestate GateAVCaptureSystemPressureStateApp com.example.gate.avcapturesystempressurestate arm64 "-framework AVFoundation"
build_one avcapturetimecodegenerator GateAVCaptureTimecodeGeneratorApp com.example.gate.avcapturetimecodegenerator arm64 "-framework AVFoundation"
build_one avcompositiontrackformatdescriptionreplacement GateAVCompositionTrackFormatDescriptionReplacementApp com.example.gate.avcompositiontrackformatdescriptionreplacement arm64 "-framework AVFoundation"
build_one avcontentkey GateAVContentKeyApp com.example.gate.avcontentkey arm64 "-framework AVFoundation"
build_one avcontentkeyrequest GateAVContentKeyRequestApp com.example.gate.avcontentkeyrequest arm64 "-framework AVFoundation"
build_one avcontentkeyresponse GateAVContentKeyResponseApp com.example.gate.avcontentkeyresponse arm64 "-framework AVFoundation"
build_one avcontentkeysession GateAVContentKeySessionApp com.example.gate.avcontentkeysession arm64 "-framework AVFoundation"
build_one avcontentkeyspecifier GateAVContentKeySpecifierApp com.example.gate.avcontentkeyspecifier arm64 "-framework AVFoundation"
build_one avcontinuitydevice GateAVContinuityDeviceApp com.example.gate.avcontinuitydevice arm64 "-framework AVFoundation"
build_one avcoordinatedplaybackparticipant GateAVCoordinatedPlaybackParticipantApp com.example.gate.avcoordinatedplaybackparticipant arm64 "-framework AVFoundation"
build_one avcoordinatedplaybacksuspension GateAVCoordinatedPlaybackSuspensionApp com.example.gate.avcoordinatedplaybacksuspension arm64 "-framework AVFoundation"
build_one avcustommediaselectionscheme GateAVCustomMediaSelectionSchemeApp com.example.gate.avcustommediaselectionscheme arm64 "-framework AVFoundation"
build_one avdelegatingplaybackcoordinatorplaybackcontrolcommand GateAVDelegatingPlaybackCoordinatorPlaybackControlCommandApp com.example.gate.avdelegatingplaybackcoordinatorplaybackcontrolcommand arm64 "-framework AVFoundation"
build_one avdepthdata GateAVDepthDataApp com.example.gate.avdepthdata arm64 "-framework AVFoundation"
build_one avdisplaycriteria GateAVDisplayCriteriaApp com.example.gate.avdisplaycriteria arm64 "-framework AVFoundation"
build_one avexternalstoragedevice GateAVExternalStorageDeviceApp com.example.gate.avexternalstoragedevice arm64 "-framework AVFoundation"
build_one avexternalstoragedevicediscoverysession GateAVExternalStorageDeviceDiscoverySessionApp com.example.gate.avexternalstoragedevicediscoverysession arm64 "-framework AVFoundation"
build_one avexternalsyncdevice GateAVExternalSyncDeviceApp com.example.gate.avexternalsyncdevice arm64 "-framework AVFoundation"
build_one avfragmentedassetminder GateAVFragmentedAssetMinderApp com.example.gate.avfragmentedassetminder arm64 "-framework AVFoundation"
build_one avframeraterange GateAVFrameRateRangeApp com.example.gate.avframeraterange arm64 "-framework AVFoundation"
build_one avmediadatastorage GateAVMediaDataStorageApp com.example.gate.avmediadatastorage arm64 "-framework AVFoundation"
build_one avmediaextensionproperties GateAVMediaExtensionPropertiesApp com.example.gate.avmediaextensionproperties arm64 "-framework AVFoundation"
build_one avmediapresentationselector GateAVMediaPresentationSelectorApp com.example.gate.avmediapresentationselector arm64 "-framework AVFoundation"
build_one avmediapresentationsetting GateAVMediaPresentationSettingApp com.example.gate.avmediapresentationsetting arm64 "-framework AVFoundation"
build_one avmediaselection GateAVMediaSelectionApp com.example.gate.avmediaselection arm64 "-framework AVFoundation"
build_one avmediaselectiongroup GateAVMediaSelectionGroupApp com.example.gate.avmediaselectiongroup arm64 "-framework AVFoundation"
build_one avmediaselectionoption GateAVMediaSelectionOptionApp com.example.gate.avmediaselectionoption arm64 "-framework AVFoundation"
build_one avmetadatagroup GateAVMetadataGroupApp com.example.gate.avmetadatagroup arm64 "-framework AVFoundation"
build_one avmetadataitem GateAVMetadataItemApp com.example.gate.avmetadataitem arm64 "-framework AVFoundation"
build_one avmetadataitemfilter GateAVMetadataItemFilterApp com.example.gate.avmetadataitemfilter arm64 "-framework AVFoundation"
build_one avmetadataitemvaluerequest GateAVMetadataItemValueRequestApp com.example.gate.avmetadataitemvaluerequest arm64 "-framework AVFoundation"
build_one avmetadataobject GateAVMetadataObjectApp com.example.gate.avmetadataobject arm64 "-framework AVFoundation"
build_one avmetricevent GateAVMetricEventApp com.example.gate.avmetricevent arm64 "-framework AVFoundation"
build_one avmetriceventstream GateAVMetricEventStreamApp com.example.gate.avmetriceventstream arm64 "-framework AVFoundation"
build_one avmetricmediarendition GateAVMetricMediaRenditionApp com.example.gate.avmetricmediarendition arm64 "-framework AVFoundation"
build_one avoutputsettingsassistant GateAVOutputSettingsAssistantApp com.example.gate.avoutputsettingsassistant arm64 "-framework AVFoundation"
build_one avplannedsegmentconfiguration GateAVPlannedSegmentConfigurationApp com.example.gate.avplannedsegmentconfiguration arm64 "-framework AVFoundation"
build_one avplannedsegmentwritingrequest GateAVPlannedSegmentWritingRequestApp com.example.gate.avplannedsegmentwritingrequest arm64 "-framework AVFoundation"
build_one avplaybackcoordinationmedium GateAVPlaybackCoordinationMediumApp com.example.gate.avplaybackcoordinationmedium arm64 "-framework AVFoundation"
build_one avplaybackcoordinator GateAVPlaybackCoordinatorApp com.example.gate.avplaybackcoordinator arm64 "-framework AVFoundation"
build_one avplayerinterstitialevent GateAVPlayerInterstitialEventApp com.example.gate.avplayerinterstitialevent arm64 "-framework AVFoundation"
build_one avplayerinterstitialeventmonitor GateAVPlayerInterstitialEventMonitorApp com.example.gate.avplayerinterstitialeventmonitor arm64 "-framework AVFoundation"
build_one avplayeritemaccesslog GateAVPlayerItemAccessLogApp com.example.gate.avplayeritemaccesslog arm64 "-framework AVFoundation"
build_one avplayeritemaccesslogevent GateAVPlayerItemAccessLogEventApp com.example.gate.avplayeritemaccesslogevent arm64 "-framework AVFoundation"
build_one avplayeritemerrorlog GateAVPlayerItemErrorLogApp com.example.gate.avplayeritemerrorlog arm64 "-framework AVFoundation"
build_one avplayeritemerrorlogevent GateAVPlayerItemErrorLogEventApp com.example.gate.avplayeritemerrorlogevent arm64 "-framework AVFoundation"
build_one avplayeritemintegratedtimeline GateAVPlayerItemIntegratedTimelineApp com.example.gate.avplayeritemintegratedtimeline arm64 "-framework AVFoundation"
build_one avplayeritemintegratedtimelinesnapshot GateAVPlayerItemIntegratedTimelineSnapshotApp com.example.gate.avplayeritemintegratedtimelinesnapshot arm64 "-framework AVFoundation"
build_one avplayeritemmediadatacollector GateAVPlayerItemMediaDataCollectorApp com.example.gate.avplayeritemmediadatacollector arm64 "-framework AVFoundation"
build_one avplayeritemoutput GateAVPlayerItemOutputApp com.example.gate.avplayeritemoutput arm64 "-framework AVFoundation"
build_one avplayeritemsamplebufferoutputconfiguration GateAVPlayerItemSampleBufferOutputConfigurationApp com.example.gate.avplayeritemsamplebufferoutputconfiguration arm64 "-framework AVFoundation"
build_one avplayeritemsegment GateAVPlayerItemSegmentApp com.example.gate.avplayeritemsegment arm64 "-framework AVFoundation"
build_one avplayeritemtrack GateAVPlayerItemTrackApp com.example.gate.avplayeritemtrack arm64 "-framework AVFoundation"
build_one avplayermediaselectioncriteria GateAVPlayerMediaSelectionCriteriaApp com.example.gate.avplayermediaselectioncriteria arm64 "-framework AVFoundation"
build_one avplayervideooutput GateAVPlayerVideoOutputApp com.example.gate.avplayervideooutput arm64 "-framework AVFoundation"
build_one avportraiteffectsmatte GateAVPortraitEffectsMatteApp com.example.gate.avportraiteffectsmatte arm64 "-framework AVFoundation"
build_one avprovideostorage GateAVProVideoStorageApp com.example.gate.avprovideostorage arm64 "-framework AVFoundation"
build_one avrenderedcaptionimage GateAVRenderedCaptionImageApp com.example.gate.avrenderedcaptionimage arm64 "-framework AVFoundation"
build_one avroutedetector GateAVRouteDetectorApp com.example.gate.avroutedetector arm64 "-framework AVFoundation"
build_one avsamplebufferaudiorenderer GateAVSampleBufferAudioRendererApp com.example.gate.avsamplebufferaudiorenderer arm64 "-framework AVFoundation"
build_one avsamplebuffergenerator GateAVSampleBufferGeneratorApp com.example.gate.avsamplebuffergenerator arm64 "-framework AVFoundation"
build_one avsamplebuffergeneratorbatch GateAVSampleBufferGeneratorBatchApp com.example.gate.avsamplebuffergeneratorbatch arm64 "-framework AVFoundation"
build_one avsamplebufferrendersynchronizer GateAVSampleBufferRenderSynchronizerApp com.example.gate.avsamplebufferrendersynchronizer arm64 "-framework AVFoundation"
build_one avsamplebufferrequest GateAVSampleBufferRequestApp com.example.gate.avsamplebufferrequest arm64 "-framework AVFoundation"
build_one avsamplebuffervideorenderer GateAVSampleBufferVideoRendererApp com.example.gate.avsamplebuffervideorenderer arm64 "-framework AVFoundation"
build_one avsamplecursor GateAVSampleCursorApp com.example.gate.avsamplecursor arm64 "-framework AVFoundation"
build_one avsemanticsegmentationmatte GateAVSemanticSegmentationMatteApp com.example.gate.avsemanticsegmentationmatte arm64 "-framework AVFoundation"
build_one avspatialvideoconfiguration GateAVSpatialVideoConfigurationApp com.example.gate.avspatialvideoconfiguration arm64 "-framework AVFoundation"
build_one avtextstylerule GateAVTextStyleRuleApp com.example.gate.avtextstylerule arm64 "-framework AVFoundation"
build_one avvideocomposition GateAVVideoCompositionApp com.example.gate.avvideocomposition arm64 "-framework AVFoundation"
build_one avvideocompositioncoreanimationtool GateAVVideoCompositionCoreAnimationToolApp com.example.gate.avvideocompositioncoreanimationtool arm64 "-framework AVFoundation"
build_one avvideocompositioninstruction GateAVVideoCompositionInstructionApp com.example.gate.avvideocompositioninstruction arm64 "-framework AVFoundation"
build_one avvideocompositionlayerinstruction GateAVVideoCompositionLayerInstructionApp com.example.gate.avvideocompositionlayerinstruction arm64 "-framework AVFoundation"
build_one avvideocompositionrendercontext GateAVVideoCompositionRenderContextApp com.example.gate.avvideocompositionrendercontext arm64 "-framework AVFoundation"
build_one avvideocompositionrenderhint GateAVVideoCompositionRenderHintApp com.example.gate.avvideocompositionrenderhint arm64 "-framework AVFoundation"
build_one avvideooutputspecification GateAVVideoOutputSpecificationApp com.example.gate.avvideooutputspecification arm64 "-framework AVFoundation"
build_one avvideoperformancemetrics GateAVVideoPerformanceMetricsApp com.example.gate.avvideoperformancemetrics arm64 "-framework AVFoundation"
build_one avcapturedevicedescriptor GateAVCaptureDeviceDescriptorApp com.example.gate.avcapturedevicedescriptor arm64 "-framework AVKit"
build_one avcapturedevicedirectioncoordinator GateAVCaptureDeviceDirectionCoordinatorApp com.example.gate.avcapturedevicedirectioncoordinator arm64 "-framework AVKit"
build_one avcapturedevicedirectionmap GateAVCaptureDeviceDirectionMapApp com.example.gate.avcapturedevicedirectionmap arm64 "-framework AVKit"
build_one avcaptureevent GateAVCaptureEventApp com.example.gate.avcaptureevent arm64 "-framework AVKit"
build_one avcaptureeventinteraction GateAVCaptureEventInteractionApp com.example.gate.avcaptureeventinteraction arm64 "-framework AVKit"
build_one avcaptureeventsound GateAVCaptureEventSoundApp com.example.gate.avcaptureeventsound arm64 "-framework AVKit"
build_one avcontentproposal GateAVContentProposalApp com.example.gate.avcontentproposal arm64 "-framework AVKit"
build_one avdisplaymanager GateAVDisplayManagerApp com.example.gate.avdisplaymanager arm64 "-framework AVKit"
build_one avgroupexperiencecoordinator GateAVGroupExperienceCoordinatorApp com.example.gate.avgroupexperiencecoordinator arm64 "-framework AVKit"
build_one avinputpickerinteraction GateAVInputPickerInteractionApp com.example.gate.avinputpickerinteraction arm64 "-framework AVKit"
build_one avinterfacealbumartwork GateAVInterfaceAlbumArtworkApp com.example.gate.avinterfacealbumartwork arm64 "-framework AVKit"
build_one avinterfacemediaselectionoptionsource GateAVInterfaceMediaSelectionOptionSourceApp com.example.gate.avinterfacemediaselectionoptionsource arm64 "-framework AVKit"
build_one avinterfacemetadata GateAVInterfaceMetadataApp com.example.gate.avinterfacemetadata arm64 "-framework AVKit"
build_one avinterfacemetadatatemplate GateAVInterfaceMetadataTemplateApp com.example.gate.avinterfacemetadatatemplate arm64 "-framework AVKit"
build_one avinterfacetimelinesegment GateAVInterfaceTimelineSegmentApp com.example.gate.avinterfacetimelinesegment arm64 "-framework AVKit"
build_one avinterstitialtimerange GateAVInterstitialTimeRangeApp com.example.gate.avinterstitialtimerange arm64 "-framework AVKit"
build_one avlegiblemediaoptionsmenucontroller GateAVLegibleMediaOptionsMenuControllerApp com.example.gate.avlegiblemediaoptionsmenucontroller arm64 "-framework AVKit"
build_one avnavigationmarkersgroup GateAVNavigationMarkersGroupApp com.example.gate.avnavigationmarkersgroup arm64 "-framework AVKit"
build_one avpictureinpicturecontrollercontentsource GateAVPictureInPictureControllerContentSourceApp com.example.gate.avpictureinpicturecontrollercontentsource arm64 "-framework AVKit"
build_one avplaybackspeed GateAVPlaybackSpeedApp com.example.gate.avplaybackspeed arm64 "-framework AVKit"
build_one avplaybackuserinterfacecontentartwork GateAVPlaybackUserInterfaceContentArtworkApp com.example.gate.avplaybackuserinterfacecontentartwork arm64 "-framework AVKit"
build_one avplaybackuserinterfacecontentmetadata GateAVPlaybackUserInterfaceContentMetadataApp com.example.gate.avplaybackuserinterfacecontentmetadata arm64 "-framework AVKit"
build_one avplaybackuserinterfacecontentmetadatatemplate GateAVPlaybackUserInterfaceContentMetadataTemplateApp com.example.gate.avplaybackuserinterfacecontentmetadatatemplate arm64 "-framework AVKit"
build_one avplaybackuserinterfacecontentvideoproperties GateAVPlaybackUserInterfaceContentVideoPropertiesApp com.example.gate.avplaybackuserinterfacecontentvideoproperties arm64 "-framework AVKit"
build_one avplaybackuserinterfacemediaselectionoption GateAVPlaybackUserInterfaceMediaSelectionOptionApp com.example.gate.avplaybackuserinterfacemediaselectionoption arm64 "-framework AVKit"
build_one avplaybackuserinterfaceplaybackposition GateAVPlaybackUserInterfacePlaybackPositionApp com.example.gate.avplaybackuserinterfaceplaybackposition arm64 "-framework AVKit"
build_one avplaybackuserinterfacetimelinesegment GateAVPlaybackUserInterfaceTimelineSegmentApp com.example.gate.avplaybackuserinterfacetimelinesegment arm64 "-framework AVKit"
build_one avportalviewport GateAVPortalViewportApp com.example.gate.avportalviewport arm64 "-framework AVKit"
build_one avviewport GateAVViewportApp com.example.gate.avviewport arm64 "-framework AVKit"
build_one avcustomdeviceroute GateAVCustomDeviceRouteApp com.example.gate.avcustomdeviceroute arm64 "-framework AVRouting"
build_one avcustomroutingactionitem GateAVCustomRoutingActionItemApp com.example.gate.avcustomroutingactionitem arm64 "-framework AVRouting"
build_one avcustomroutingcontroller GateAVCustomRoutingControllerApp com.example.gate.avcustomroutingcontroller arm64 "-framework AVRouting"
build_one avcustomroutingevent GateAVCustomRoutingEventApp com.example.gate.avcustomroutingevent arm64 "-framework AVRouting"
build_one avcustomroutingpartialip GateAVCustomRoutingPartialIPApp com.example.gate.avcustomroutingpartialip arm64 "-framework AVRouting"
build_one avroutingplaybackarbiter GateAVRoutingPlaybackArbiterApp com.example.gate.avroutingplaybackarbiter arm64 "-framework AVRouting"
build_one avsystemroute GateAVSystemRouteApp com.example.gate.avsystemroute arm64 "-framework AVSystemRouting"
build_one avsystemroutecontroller GateAVSystemRouteControllerApp com.example.gate.avsystemroutecontroller arm64 "-framework AVSystemRouting"
build_one avsystemroutedatachannel GateAVSystemRouteDataChannelApp com.example.gate.avsystemroutedatachannel arm64 "-framework AVSystemRouting"
build_one avsystemrouteevent GateAVSystemRouteEventApp com.example.gate.avsystemrouteevent arm64 "-framework AVSystemRouting"
build_one avsystemroutemediasession GateAVSystemRouteMediaSessionApp com.example.gate.avsystemroutemediasession arm64 "-framework AVSystemRouting"
build_one avsystemroutesession GateAVSystemRouteSessionApp com.example.gate.avsystemroutesession arm64 "-framework AVSystemRouting"
build_one axbraillemap GateAXBrailleMapApp com.example.gate.axbraillemap arm64 "-framework Accessibility"
build_one axbrailletable GateAXBrailleTableApp com.example.gate.axbrailletable arm64 "-framework Accessibility"
build_one axbrailletranslationresult GateAXBrailleTranslationResultApp com.example.gate.axbrailletranslationresult arm64 "-framework Accessibility"
build_one axbrailletranslator GateAXBrailleTranslatorApp com.example.gate.axbrailletranslator arm64 "-framework Accessibility"
build_one axcategoricaldataaxisdescriptor GateAXCategoricalDataAxisDescriptorApp com.example.gate.axcategoricaldataaxisdescriptor arm64 "-framework Accessibility"
build_one axchartdescriptor GateAXChartDescriptorApp com.example.gate.axchartdescriptor arm64 "-framework Accessibility"
build_one axcustomcontent GateAXCustomContentApp com.example.gate.axcustomcontent arm64 "-framework Accessibility"
build_one axdatapoint GateAXDataPointApp com.example.gate.axdatapoint arm64 "-framework Accessibility"
build_one axdatapointvalue GateAXDataPointValueApp com.example.gate.axdatapointvalue arm64 "-framework Accessibility"
build_one axdataseriesdescriptor GateAXDataSeriesDescriptorApp com.example.gate.axdataseriesdescriptor arm64 "-framework Accessibility"
build_one axfeatureoverridesession GateAXFeatureOverrideSessionApp com.example.gate.axfeatureoverridesession arm64 "-framework Accessibility"
build_one axfeatureoverridesessionmanager GateAXFeatureOverrideSessionManagerApp com.example.gate.axfeatureoverridesessionmanager arm64 "-framework Accessibility"
build_one axliveaudiograph GateAXLiveAudioGraphApp com.example.gate.axliveaudiograph arm64 "-framework Accessibility"
build_one axmathexpression GateAXMathExpressionApp com.example.gate.axmathexpression arm64 "-framework Accessibility"
build_one axmathexpressionfenced GateAXMathExpressionFencedApp com.example.gate.axmathexpressionfenced arm64 "-framework Accessibility"
build_one axmathexpressionfraction GateAXMathExpressionFractionApp com.example.gate.axmathexpressionfraction arm64 "-framework Accessibility"
build_one axmathexpressionidentifier GateAXMathExpressionIdentifierApp com.example.gate.axmathexpressionidentifier arm64 "-framework Accessibility"
build_one axmathexpressionmultiscript GateAXMathExpressionMultiscriptApp com.example.gate.axmathexpressionmultiscript arm64 "-framework Accessibility"
