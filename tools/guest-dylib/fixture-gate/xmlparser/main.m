// App-gate fixture: NSXMLParser edges. Namespace
// processing with prefix mapping, DTD defaults and entity
// expansion, CDATA, comment and processing instruction
// events; external entity resolution through the delegate,
// ignorable whitespace and declaration events;
// well-formedness errors with parserError identity,
// delegate abort, encodings and the external entity
// policy. Labels plus swatch pixels (red ready, green
// run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)absoluteString;
@end

@interface NSSet : NSObject
+ (NSSet *)setWithObject:(id)object;
- (NSUInteger)count;
- (BOOL)containsObject:(id)object;
@end

@interface NSInputStream : NSObject
+ (NSInputStream *)inputStreamWithData:(NSData *)data;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
#define check(...) do { \
    if (!(__VA_ARGS__)) { \
        if (g_failures < 8) g_fail_lines[g_failures] = __LINE__; \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSString *gateLabel(NSString *prefix) {
    NSString *label = [NSString stringWithFormat:
        @"%@ F:%ld@%ld", prefix,
        (long)g_failures, (long)g_first_fail];
    for (NSInteger i = 0; i < g_failures && i < 8; i++) {
        label = [label stringByAppendingFormat:
            @",%ld", (long)g_fail_lines[i]];
    }
    return label;
}

static NSData *gateData(NSString *text) {
    return [text dataUsingEncoding:4];
}

@interface GateRecorder : NSObject {
    NSMutableString *_log;
    BOOL _abortOnItem;
    NSInteger _errors;
    NSInteger _lastErrorCode;
    id _lastError;
    NSInteger _rootLine;
    NSString *_resolveText;
}
- (NSString *)log;
- (void)reset;
- (void)setAbortOnItem:(BOOL)flag;
- (NSInteger)errors;
- (NSInteger)lastErrorCode;
- (id)lastError;
- (NSInteger)rootLine;
- (void)setResolveText:(NSString *)text;
@end

@implementation GateRecorder
- (id)init {
    self = [super init];
    _log = [[NSMutableString alloc] init];
    return self;
}
- (NSString *)log { return _log; }
- (void)reset {
    [_log setString:@""];
    _errors = 0;
    _lastErrorCode = 0;
    _lastError = nil;
    _rootLine = 0;
}
- (void)setAbortOnItem:(BOOL)flag { _abortOnItem = flag; }
- (NSInteger)errors { return _errors; }
- (NSInteger)lastErrorCode { return _lastErrorCode; }
- (id)lastError { return _lastError; }
- (NSInteger)rootLine { return _rootLine; }
- (void)setResolveText:(NSString *)text { _resolveText = text; }
- (void)parserDidStartDocument:(NSXMLParser *)parser {
    [_log appendString:@"S;"];
}
- (void)parserDidEndDocument:(NSXMLParser *)parser {
    [_log appendString:@"E;"];
}
- (void)parser:(NSXMLParser *)parser
    didStartElement:(NSString *)elementName
    namespaceURI:(NSString *)namespaceURI
    qualifiedName:(NSString *)qName
    attributes:(NSDictionary *)attributeDict {
    [_log appendFormat:@"<%@|%@|%@|%lu>;",
        elementName,
        namespaceURI ? namespaceURI : @"-",
        qName ? qName : @"-",
        (unsigned long)[attributeDict count]];
    if ([elementName isEqualToString:@"root"]) {
        _rootLine = [parser lineNumber];
        check([parser columnNumber] >= 1);
    }
    if ([elementName isEqualToString:@"item"] &&
        [attributeDict count] > 0) {
        check([[attributeDict objectForKey:@"kind"]
            isEqualToString:@"plain"]);
    }
    if ([elementName isEqualToString:@"item"]) {
        if (_abortOnItem) {
            [parser abortParsing];
        }
    }
}
- (void)parser:(NSXMLParser *)parser
    didEndElement:(NSString *)elementName
    namespaceURI:(NSString *)namespaceURI
    qualifiedName:(NSString *)qName {
    [_log appendFormat:@"</%@>;", elementName];
}
- (void)parser:(NSXMLParser *)parser
    didStartMappingPrefix:(NSString *)prefix
    toURI:(NSString *)namespaceURI {
    [_log appendFormat:@"map:%@=%@;", prefix, namespaceURI];
}
- (void)parser:(NSXMLParser *)parser
    didEndMappingPrefix:(NSString *)prefix {
    [_log appendFormat:@"unmap:%@;", prefix];
}
- (void)parser:(NSXMLParser *)parser
    foundCharacters:(NSString *)string {
    [_log appendFormat:@"[%@];", string];
}
- (void)parser:(NSXMLParser *)parser
    foundIgnorableWhitespace:(NSString *)whitespaceString {
    [_log appendFormat:@"W%lu;",
        (unsigned long)[whitespaceString length]];
}
- (void)parser:(NSXMLParser *)parser
    foundComment:(NSString *)comment {
    [_log appendFormat:@"comment:%@;", comment];
}
- (void)parser:(NSXMLParser *)parser
    foundCDATA:(NSData *)CDATABlock {
    NSString *text = [[NSString alloc]
        initWithData:CDATABlock encoding:4];
    [_log appendFormat:@"cdata:%@;", text];
}
- (void)parser:(NSXMLParser *)parser
    foundProcessingInstructionWithTarget:(NSString *)target
    data:(NSString *)data {
    [_log appendFormat:@"pi:%@=%@;", target, data];
}
- (void)parser:(NSXMLParser *)parser
    foundElementDeclarationWithName:(NSString *)elementName
    model:(NSString *)model {
    [_log appendFormat:@"elem:%@:%@;", elementName, model];
}
- (void)parser:(NSXMLParser *)parser
    foundAttributeDeclarationWithName:(NSString *)attributeName
    forElement:(NSString *)elementName
    type:(NSString *)type
    defaultValue:(NSString *)defaultValue {
    [_log appendFormat:@"attr:%@.%@:%@=%@;",
        elementName, attributeName, type,
        defaultValue ? defaultValue : @"-"];
}
- (void)parser:(NSXMLParser *)parser
    foundInternalEntityDeclarationWithName:(NSString *)name
    value:(NSString *)value {
    [_log appendFormat:@"ient:%@=%@;", name, value];
}
- (void)parser:(NSXMLParser *)parser
    foundExternalEntityDeclarationWithName:(NSString *)name
    publicID:(NSString *)publicID
    systemID:(NSString *)systemID {
    [_log appendFormat:@"eent:%@=%@/%@;", name,
        publicID ? publicID : @"-", systemID];
}
- (void)parser:(NSXMLParser *)parser
    foundUnparsedEntityDeclarationWithName:(NSString *)name
    publicID:(NSString *)publicID
    systemID:(NSString *)systemID
    notationName:(NSString *)notationName {
    [_log appendFormat:@"uent:%@=%@/%@/%@;", name,
        publicID ? publicID : @"-", systemID, notationName];
}
- (void)parser:(NSXMLParser *)parser
    foundNotationDeclarationWithName:(NSString *)name
    publicID:(NSString *)publicID
    systemID:(NSString *)systemID {
    [_log appendFormat:@"notation:%@=%@/%@;", name,
        publicID ? publicID : @"-",
        systemID ? systemID : @"-"];
}
- (NSData *)parser:(NSXMLParser *)parser
    resolveExternalEntityName:(NSString *)name
    systemID:(NSString *)systemID {
    [_log appendFormat:@"resolve:%@=%@;", name, systemID];
    if (!_resolveText) {
        return nil;
    }
    return gateData(_resolveText);
}
- (void)parser:(NSXMLParser *)parser
    parseErrorOccurred:(NSError *)parseError {
    _errors++;
    _lastErrorCode = [parseError code];
    _lastError = parseError;
    [_log appendFormat:@"err:%ld;", (long)[parseError code]];
}
@end

@interface GateParserViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    GateRecorder *_recorder;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateParserViewController
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 550, 110, 50)];
    [button setTitle:title forState:UIControlStateNormal];
    [button addTarget:self action:action
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:button];
    return button;
}

- (NSXMLParser *)parserFor:(NSString *)xml {
    NSXMLParser *parser = [[NSXMLParser alloc]
        initWithData:gateData(xml)];
    [parser setDelegate:_recorder];
    return parser;
}

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"NSXMLParser"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];
    _swatch = [[UIView alloc]
        initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];
    _stateLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self buttonWithTitle:@"Run" x:60
        action:@selector(runTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    _recorder = [[GateRecorder alloc] init];
    check([NSXMLParser superclass] == [NSObject class]);

    // Namespaces, prefix mapping, DTD defaults, internal
    // entity expansion, CDATA, comment and PI events.
    NSString *xml =
        @"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"
        @"<!DOCTYPE root ["
        @"<!ENTITY greet \"Hello &amp; welcome\">"
        @"<!ATTLIST p:item kind CDATA \"plain\">"
        @"<!ATTLIST item kind CDATA \"plain\">]>\n"
        @"<!--top--><?pi data?>"
        @"<root xmlns=\"urn:default\" xmlns:p=\"urn:p\">"
        @"<p:item id=\"7\">&greet;&#65;"
        @"<![CDATA[<raw>]]></p:item>"
        @"<item/></root>";
    NSXMLParser *parser = [self parserFor:xml];
    check([parser delegate] == _recorder);
    check(![parser shouldProcessNamespaces]);
    check(![parser shouldResolveExternalEntities]);
    check([parser externalEntityResolvingPolicy] ==
        NSXMLParserResolveExternalEntitiesNever);
    check([parser allowedExternalEntityURLs] == nil);
    check([parser parserError] == nil);
    [parser setShouldProcessNamespaces:YES];
    [parser setShouldReportNamespacePrefixes:YES];
    check([parser shouldProcessNamespaces]);
    check([parser shouldReportNamespacePrefixes]);
    check([parser parse]);
    check([parser parserError] == nil);
    check([parser publicID] == nil);
    check([parser systemID] == nil);
    check([_recorder rootLine] == 3);
    check([[_recorder log] isEqualToString:
        @"S;ient:greet=Hello &amp; welcome;"
        @"attr:p:item.kind:CDATA=plain;"
        @"attr:item.kind:CDATA=plain;"
        @"comment:top;pi:pi=data;"
        @"map:=urn:default;map:p=urn:p;"
        @"<root|urn:default|root|0>;"
        @"<item|urn:p|p:item|2>;"
        @"[Hello & welcome];[A];cdata:<raw>;"
        @"</item>;<item|urn:default|item|1>;</item>;"
        @"</root>;unmap:p;unmap:;E;"]);

    // Without namespace processing names stay qualified
    // and xmlns declarations are ordinary attributes.
    [_recorder reset];
    parser = [self parserFor:
        @"<p:a xmlns:p=\"urn:p\" x=\"1\">t</p:a>"];
    check([parser parse]);
    check([[_recorder log] isEqualToString:
        @"S;<p:a|-|-|2>;[t];</p:a>;E;"]);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:gateLabel(@"Parser Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // External entity resolved by the delegate.
    [_recorder reset];
    [_recorder setResolveText:@"<sub>deep</sub>"];
    NSXMLParser *parser = [self parserFor:
        @"<!DOCTYPE root ["
        @"<!ENTITY ext SYSTEM \"ext.xml\">]>"
        @"<root>&ext;</root>"];
    [parser setShouldResolveExternalEntities:YES];
    check([parser shouldResolveExternalEntities]);
    check([parser externalEntityResolvingPolicy] ==
        NSXMLParserResolveExternalEntitiesAlways);
    check([parser parse]);
    check([[_recorder log] isEqualToString:
        @"S;eent:ext=-/ext.xml;<root|-|root|0>;"
        @"resolve:ext=ext.xml;<sub|-|sub|0>;[deep];"
        @"</sub>;</root>;E;"]);
    [_recorder setResolveText:nil];

    // Ignorable whitespace under an element-only model,
    // plus element declarations.
    [_recorder reset];
    parser = [self parserFor:
        @"<!DOCTYPE root [<!ELEMENT root (a)>"
        @"<!ELEMENT a (#PCDATA)>]>"
        @"<root>\n <a>x</a>\n</root>"];
    check([parser parse]);
    check([[_recorder log] isEqualToString:
        @"S;elem:root:(a);elem:a:(#PCDATA);"
        @"<root|-|root|0>;W3;<a|-|a|0>;[x];</a>;W2;"
        @"</root>;E;"]);

    // Notation, unparsed and external entity declarations
    // and DOCTYPE identifiers.
    [_recorder reset];
    parser = [self parserFor:
        @"<!DOCTYPE root PUBLIC \"-//X//DTD//EN\" "
        @"\"root.dtd\" ["
        @"<!NOTATION gif SYSTEM \"viewer\">"
        @"<!ENTITY logo SYSTEM \"logo.gif\" NDATA gif>"
        @"<!ENTITY ext PUBLIC \"-//X//ENT//EN\" "
        @"\"ext.xml\">]>"
        @"<root/>"];
    check([parser parse]);
    check([[parser publicID] isEqualToString:@"-//X//DTD//EN"]);
    check([[parser systemID] isEqualToString:@"root.dtd"]);
    check([[_recorder log] isEqualToString:
        @"S;notation:gif=-/viewer;"
        @"uent:logo=-/logo.gif/gif;"
        @"eent:ext=-//X//ENT//EN/ext.xml;"
        @"<root|-|root|0>;</root>;E;"]);

    // Stream initializer.
    [_recorder reset];
    NSInputStream *stream = [NSInputStream
        inputStreamWithData:gateData(@"<root>s</root>")];
    parser = [[NSXMLParser alloc] initWithStream:stream];
    [parser setDelegate:_recorder];
    check([parser parse]);
    check([[_recorder log] isEqualToString:
        @"S;<root|-|root|0>;[s];</root>;E;"]);

    // Policy and allowed URL set round-trip.
    parser = [self parserFor:@"<root/>"];
    [parser setExternalEntityResolvingPolicy:
        NSXMLParserResolveExternalEntitiesSameOriginOnly];
    check([parser externalEntityResolvingPolicy] == 2);
    check([parser shouldResolveExternalEntities]);
    NSURL *allowed = [NSURL
        fileURLWithPath:@"/tmp/ext.xml"];
    [parser setAllowedExternalEntityURLs:
        [NSSet setWithObject:allowed]];
    id urls = [parser allowedExternalEntityURLs];
    check([urls count] == 1);
    check([urls containsObject:allowed]);
    [parser setAllowedExternalEntityURLs:nil];
    check([parser allowedExternalEntityURLs] == nil);
    [parser setShouldResolveExternalEntities:NO];
    check([parser externalEntityResolvingPolicy] == 0);
    check(![parser shouldResolveExternalEntities]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Tag mismatch: NO, error 76, delegate error is the
    // parserError object, no end-document event.
    [_recorder reset];
    NSXMLParser *parser = [self parserFor:
        @"<root><a></root>"];
    check(![parser parse]);
    check([_recorder errors] == 1);
    check([_recorder lastErrorCode] ==
        NSXMLParserTagNameMismatchError);
    check([_recorder lastError] == [parser parserError]);
    check([[[parser parserError] domain]
        isEqualToString:NSXMLParserErrorDomain]);
    check([[_recorder log] isEqualToString:
        @"S;<root|-|root|0>;<a|-|a|0>;err:76;"]);

    // Empty and source-less documents, duplicate
    // attributes and undefined entities.
    [_recorder reset];
    parser = [self parserFor:@""];
    check(![parser parse]);
    check([[parser parserError] code] ==
        NSXMLParserEmptyDocumentError);
    parser = [[NSXMLParser alloc] init];
    [parser setDelegate:_recorder];
    check(![parser parse]);
    check([[parser parserError] code] ==
        NSXMLParserEmptyDocumentError);
    parser = [self parserFor:@"<root a=\"1\" a=\"2\"/>"];
    check(![parser parse]);
    check([[parser parserError] code] ==
        NSXMLParserAttributeRedefinedError);
    parser = [self parserFor:@"<root>&nope;</root>"];
    check(![parser parse]);
    check([[parser parserError] code] == 23);

    // Delegate abort stops delivery with error 512.
    [_recorder reset];
    [_recorder setAbortOnItem:YES];
    parser = [self parserFor:
        @"<root><item/><item/></root>"];
    check(![parser parse]);
    check([[parser parserError] code] ==
        NSXMLParserDelegateAbortedParseError);
    check([[_recorder log] isEqualToString:
        @"S;<root|-|root|0>;<item|-|item|0>;err:512;"]);
    [_recorder setAbortOnItem:NO];

    // UTF-16LE with BOM and ISO-8859-1 declaration.
    [_recorder reset];
    const char *utf16Text = "<root>cafe</root>";
    unsigned char utf16[64];
    NSUInteger utf16Length = 0;
    utf16[utf16Length++] = 0xFF;
    utf16[utf16Length++] = 0xFE;
    for (const char *p = utf16Text; *p; p++) {
        utf16[utf16Length++] = (unsigned char)*p;
        utf16[utf16Length++] = 0;
    }
    parser = [[NSXMLParser alloc] initWithData:
        [NSData dataWithBytes:utf16 length:utf16Length]];
    [parser setDelegate:_recorder];
    check([parser parse]);
    check([[_recorder log] isEqualToString:
        @"S;<root|-|root|0>;[cafe];</root>;E;"]);
    [_recorder reset];
    const char latin1[] =
        "<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>"
        "<root>caf\xe9</root>";
    parser = [[NSXMLParser alloc] initWithData:
        [NSData dataWithBytes:latin1
            length:sizeof(latin1) - 1]];
    [parser setDelegate:_recorder];
    check([parser parse]);
    check([[_recorder log] rangeOfString:@"[caf"].location
        != NSNotFound);

    // Unloadable contents URLs answer nil; re-init parses
    // the new document.
    check([[NSXMLParser alloc] initWithContentsOfURL:
        [NSURL fileURLWithPath:@"/no/such/file.xml"]] == nil);
    check([[NSXMLParser alloc] initWithContentsOfURL:
        [NSURL URLWithString:@"https://example.com/x.xml"]]
        == nil);
    [_recorder reset];
    parser = [self parserFor:@"<old/>"];
    check([parser parse]);
    parser = [parser initWithData:gateData(@"<new/>")];
    [parser setDelegate:_recorder];
    [_recorder reset];
    check([parser parse]);
    check([[_recorder log] isEqualToString:
        @"S;<new|-|new|0>;</new>;E;"]);
    [parser setDelegate:nil];
    check([parser delegate] == nil);
    check([parser parse]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateParserAppDelegate : NSObject {
    UIWindow *_window;
    GateParserViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateParserAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateParserViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateParserAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
