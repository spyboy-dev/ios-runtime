// App-gate fixture: FileManager. The NSFileManager shape
// real apps use for caches, documents and downloads:
// defaultManager singleton, search-path and temporary
// directories, create directory/file (parents are never
// created implicitly, existing destinations are 516,
// missing sources and directories are 260 in
// NSCocoaErrorDomain), contents and attributes (a final
// symlink reports its own type and size), permission bits
// driving readable/writable/executable/deletable, copy and
// move of files and directory trees, subpaths and the
// directory enumerator, file-system attributes, NSData and
// NSString interop, relative and dangling symbolic links,
// hard links with reference counts, replace and trash.
// Host checks exact labels plus swatch pixels (red ready,
// green mutate, blue links). Every value is fixed; the
// fixture cleans its own root first, so reruns agree.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
- (NSString *)lastPathComponent;
- (NSURL *)URLByAppendingPathComponent:(NSString *)component;
- (BOOL)isFileURL;
@end

@interface NSDate (GateFileManager)
+ (NSDate *)dateWithTimeIntervalSinceReferenceDate:(double)seconds;
- (double)timeIntervalSinceReferenceDate;
@end

@interface NSDirectoryEnumerator : NSObject
- (id)nextObject;
- (NSArray *)allObjects;
@end

@interface NSNumber (GateFileManager)
- (unsigned long long)unsignedLongLongValue;
@end

@interface NSData (GateFileManager)
+ (NSData *)dataWithContentsOfFile:(NSString *)path;
- (BOOL)isEqualToData:(NSData *)data;
- (BOOL)writeToFile:(NSString *)path atomically:(BOOL)atomically;
@end

@interface NSString (GateFileManager)
+ (NSString *)stringWithContentsOfFile:(NSString *)path
                              encoding:(NSUInteger)encoding
                                 error:(id *)error;
- (NSString *)stringByAppendingPathComponent:(NSString *)component;
- (NSString *)lastPathComponent;
- (NSString *)pathExtension;
- (NSString *)stringByDeletingLastPathComponent;
- (NSString *)stringByDeletingPathExtension;
- (NSArray *)pathComponents;
- (NSString *)stringByStandardizingPath;
- (NSString *)stringByResolvingSymlinksInPath;
- (BOOL)isAbsolutePath;
@end

@interface NSFileManager : NSObject
+ (NSFileManager *)defaultManager;
- (BOOL)fileExistsAtPath:(NSString *)path;
- (BOOL)fileExistsAtPath:(NSString *)path isDirectory:(BOOL *)isDirectory;
- (BOOL)isReadableFileAtPath:(NSString *)path;
- (BOOL)isWritableFileAtPath:(NSString *)path;
- (BOOL)isExecutableFileAtPath:(NSString *)path;
- (BOOL)isDeletableFileAtPath:(NSString *)path;
- (NSData *)contentsAtPath:(NSString *)path;
- (BOOL)createFileAtPath:(NSString *)path
                contents:(NSData *)contents
              attributes:(NSDictionary *)attributes;
- (BOOL)createDirectoryAtPath:(NSString *)path
    withIntermediateDirectories:(BOOL)intermediates
                     attributes:(NSDictionary *)attributes
                          error:(id *)error;
- (BOOL)removeItemAtPath:(NSString *)path error:(id *)error;
- (BOOL)copyItemAtPath:(NSString *)src
                toPath:(NSString *)dst
                 error:(id *)error;
- (BOOL)moveItemAtPath:(NSString *)src
                toPath:(NSString *)dst
                 error:(id *)error;
- (NSArray *)contentsOfDirectoryAtPath:(NSString *)path
                                 error:(id *)error;
- (NSArray *)contentsOfDirectoryAtURL:(NSURL *)url
           includingPropertiesForKeys:(NSArray *)keys
                              options:(NSUInteger)options
                                error:(id *)error;
- (NSArray *)subpathsAtPath:(NSString *)path;
- (NSArray *)subpathsOfDirectoryAtPath:(NSString *)path
                                 error:(id *)error;
- (NSDirectoryEnumerator *)enumeratorAtPath:(NSString *)path;
- (NSDictionary *)attributesOfItemAtPath:(NSString *)path
                                   error:(id *)error;
- (BOOL)setAttributes:(NSDictionary *)attributes
         ofItemAtPath:(NSString *)path
                error:(id *)error;
- (NSDictionary *)attributesOfFileSystemForPath:(NSString *)path
                                          error:(id *)error;
- (NSString *)currentDirectoryPath;
- (BOOL)changeCurrentDirectoryPath:(NSString *)path;
- (NSURL *)homeDirectoryForCurrentUser;
- (NSURL *)temporaryDirectory;
- (NSArray *)URLsForDirectory:(NSUInteger)directory
                    inDomains:(NSUInteger)domains;
- (NSString *)destinationOfSymbolicLinkAtPath:(NSString *)path
                                        error:(id *)error;
- (BOOL)createSymbolicLinkAtPath:(NSString *)path
             withDestinationPath:(NSString *)destination
                           error:(id *)error;
- (BOOL)linkItemAtPath:(NSString *)src
                toPath:(NSString *)dst
                 error:(id *)error;
- (BOOL)replaceItemAtURL:(NSURL *)dst
           withItemAtURL:(NSURL *)src
          backupItemName:(NSString *)backup
                 options:(NSUInteger)options
        resultingItemURL:(NSURL **)resulting
                   error:(id *)error;
- (BOOL)trashItemAtURL:(NSURL *)url
      resultingItemURL:(NSURL **)resulting
                 error:(id *)error;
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

static NSData *gateText(NSString *text) {
    return [text dataUsingEncoding:4];
}

static BOOL gateDataEquals(NSData *data, NSString *text) {
    return data != nil && [data isEqualToData:gateText(text)];
}

static BOOL gateError(id error, NSInteger code) {
    return error != nil &&
        [[error domain] isEqualToString:@"NSCocoaErrorDomain"] &&
        [error code] == code;
}

static NSString *const kRoot = @"/tmp/gate-filemanager";

@interface GateFileManagerViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_mutateButton;
    UIButton *_linksButton;
}
- (void)mutateTapped:(UIButton *)sender;
- (void)linksTapped:(UIButton *)sender;
@end

@implementation GateFileManagerViewController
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
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"FileManager"];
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

    _mutateButton = [self buttonWithTitle:@"Mutate" x:60
        action:@selector(mutateTapped:) inView:view];
    _linksButton = [self buttonWithTitle:@"Links" x:220
        action:@selector(linksTapped:) inView:view];

    NSFileManager *fm = [NSFileManager defaultManager];
    check(fm != nil);
    check([NSFileManager defaultManager] == fm);
    id error = nil;
    [fm removeItemAtPath:kRoot error:&error];

    // Sandbox locations every app asks for first.
    check([[fm currentDirectoryPath] isEqualToString:@"/"]);
    check([[[fm temporaryDirectory] path] isEqualToString:@"/tmp"]);
    check([[fm temporaryDirectory] isFileURL]);
    check([[[fm homeDirectoryForCurrentUser] path]
        isEqualToString:@"/"]);
    NSArray *documents = [fm URLsForDirectory:9 inDomains:1];
    check([documents count] == 1);
    check([[[documents objectAtIndex:0] path]
        isEqualToString:@"/Documents"]);
    NSArray *caches = [fm URLsForDirectory:13 inDomains:1];
    check([caches count] == 1);
    check([[[caches objectAtIndex:0] path]
        hasSuffix:@"/Library/Caches"]);
    BOOL isDirectory = NO;
    check([fm fileExistsAtPath:[[caches objectAtIndex:0] path]
        isDirectory:&isDirectory] && isDirectory);

    // Directory creation: intermediates build the chain and
    // tolerate an existing directory; without them an
    // existing directory or a missing parent is an error.
    NSString *deep = [kRoot stringByAppendingPathComponent:@"sub/deep"];
    error = nil;
    check([fm createDirectoryAtPath:deep
        withIntermediateDirectories:YES attributes:nil error:&error]);
    check(error == nil);
    check([fm createDirectoryAtPath:deep
        withIntermediateDirectories:YES attributes:nil error:&error]);
    error = nil;
    check(![fm createDirectoryAtPath:deep
        withIntermediateDirectories:NO attributes:nil error:&error]);
    check(gateError(error, 516));
    error = nil;
    check(![fm createDirectoryAtPath:
            [kRoot stringByAppendingPathComponent:@"no-parent/child"]
        withIntermediateDirectories:NO attributes:nil error:&error]);
    check(error != nil);
    check(![fm fileExistsAtPath:
        [kRoot stringByAppendingPathComponent:@"no-parent"]]);

    // File creation, contents, existence and the isDirectory
    // out-parameter (one byte: guard bytes must survive).
    NSString *fileA = [kRoot stringByAppendingPathComponent:@"a.txt"];
    check([fm createFileAtPath:fileA
        contents:gateText(@"hello") attributes:nil]);
    check(gateDataEquals([fm contentsAtPath:fileA], @"hello"));
    check([fm fileExistsAtPath:fileA]);
    check(![fm fileExistsAtPath:
        [kRoot stringByAppendingPathComponent:@"missing.txt"]]);
    struct { BOOL isDir; unsigned char guard[7]; } probe;
    probe.isDir = YES;
    for (int i = 0; i < 7; i++) probe.guard[i] = 0xA5;
    check([fm fileExistsAtPath:fileA isDirectory:&probe.isDir]);
    check(probe.isDir == NO);
    BOOL guardsIntact = YES;
    for (int i = 0; i < 7; i++) {
        if (probe.guard[i] != 0xA5) guardsIntact = NO;
    }
    check(guardsIntact);
    check([fm fileExistsAtPath:kRoot isDirectory:&probe.isDir]);
    check(probe.isDir == YES);
    check(![fm fileExistsAtPath:
        [kRoot stringByAppendingPathComponent:@"missing.txt"]
        isDirectory:&probe.isDir]);
    check(probe.isDir == NO);

    // Missing parents are never created implicitly, nil
    // contents make an empty file, and rewriting truncates.
    check(![fm createFileAtPath:
            [kRoot stringByAppendingPathComponent:@"no-dir/f.txt"]
        contents:gateText(@"x") attributes:nil]);
    check(![fm fileExistsAtPath:
        [kRoot stringByAppendingPathComponent:@"no-dir"]]);
    NSString *empty = [kRoot stringByAppendingPathComponent:@"empty.txt"];
    check([fm createFileAtPath:empty contents:nil attributes:nil]);
    check([[fm contentsAtPath:empty] length] == 0);
    check([fm createFileAtPath:fileA
        contents:gateText(@"hi") attributes:nil]);
    check(gateDataEquals([fm contentsAtPath:fileA], @"hi"));
    check([fm createFileAtPath:fileA
        contents:gateText(@"hello") attributes:nil]);
    check([fm contentsAtPath:
        [kRoot stringByAppendingPathComponent:@"missing.txt"]] == nil);
    check([fm contentsAtPath:kRoot] == nil);

    // Directory listing is sorted names; a missing directory
    // and a file path are nil plus 260, not empty arrays.
    error = nil;
    NSArray *names = [fm contentsOfDirectoryAtPath:kRoot error:&error];
    check(error == nil);
    check([[names componentsJoinedByString:@","]
        isEqualToString:@"a.txt,empty.txt,sub"]);
    error = nil;
    check([fm contentsOfDirectoryAtPath:
        [kRoot stringByAppendingPathComponent:@"missing-dir"]
        error:&error] == nil);
    check(gateError(error, 260));
    error = nil;
    check([fm contentsOfDirectoryAtPath:fileA error:&error] == nil);
    check(gateError(error, 260));

    // Attributes of a regular file and of a missing item.
    error = nil;
    NSDictionary *attrs = [fm attributesOfItemAtPath:fileA error:&error];
    check(error == nil);
    check([[attrs objectForKey:@"NSFileType"]
        isEqualToString:@"NSFileTypeRegular"]);
    check([[attrs objectForKey:@"NSFileSize"] unsignedIntegerValue] == 5);
    check(([[attrs objectForKey:@"NSFilePosixPermissions"]
        unsignedIntegerValue] & 0400) != 0);
    check([[attrs objectForKey:@"NSFileReferenceCount"]
        unsignedIntegerValue] == 1);
    check([attrs objectForKey:@"NSFileModificationDate"] != nil);
    check([[attrs objectForKey:@"NSFileOwnerAccountName"]
        isEqualToString:@"mobile"]);
    NSDictionary *dirAttrs = [fm attributesOfItemAtPath:kRoot error:&error];
    check([[dirAttrs objectForKey:@"NSFileType"]
        isEqualToString:@"NSFileTypeDirectory"]);
    error = nil;
    check([fm attributesOfItemAtPath:
        [kRoot stringByAppendingPathComponent:@"missing.txt"]
        error:&error] == nil);
    check(gateError(error, 260));

    // Permission predicates on a plain file and a directory.
    check([fm isReadableFileAtPath:fileA]);
    check([fm isWritableFileAtPath:fileA]);
    check(![fm isExecutableFileAtPath:fileA]);
    check([fm isDeletableFileAtPath:fileA]);
    check([fm isExecutableFileAtPath:kRoot]);
    check(![fm isReadableFileAtPath:
        [kRoot stringByAppendingPathComponent:@"missing.txt"]]);

    // NSString path surgery apps pair with the manager.
    check([[kRoot stringByAppendingPathComponent:@"a.txt"]
        isEqualToString:@"/tmp/gate-filemanager/a.txt"]);
    check([[fileA lastPathComponent] isEqualToString:@"a.txt"]);
    check([[fileA pathExtension] isEqualToString:@"txt"]);
    check([[fileA stringByDeletingLastPathComponent]
        isEqualToString:kRoot]);
    check([[fileA stringByDeletingPathExtension]
        isEqualToString:@"/tmp/gate-filemanager/a"]);
    check([[[fileA pathComponents] componentsJoinedByString:@","]
        isEqualToString:@"/,tmp,gate-filemanager,a.txt"]);
    check([[ @"/tmp//gate/../gate" stringByStandardizingPath]
        isEqualToString:@"/tmp/gate"]);
    check([fileA isAbsolutePath]);
    check(![@"a.txt" isAbsolutePath]);
    check([[ @"/" stringByDeletingLastPathComponent]
        isEqualToString:@"/"]);

    [_stateLabel setText:gateLabel(@"Files Ready")];
}
- (void)mutateTapped:(UIButton *)sender {
    check(sender == _mutateButton);
    NSFileManager *fm = [NSFileManager defaultManager];
    NSString *fileA = [kRoot stringByAppendingPathComponent:@"a.txt"];
    NSString *fileB = [kRoot stringByAppendingPathComponent:@"b.txt"];
    id error = nil;

    // Copy: contents land, an existing destination is 516
    // and untouched, a missing source is 260, and a missing
    // destination parent is an error that creates nothing.
    check([fm copyItemAtPath:fileA toPath:fileB error:&error]);
    check(error == nil);
    check(gateDataEquals([fm contentsAtPath:fileB], @"hello"));
    check([fm createFileAtPath:fileB
        contents:gateText(@"keep") attributes:nil]);
    error = nil;
    check(![fm copyItemAtPath:fileA toPath:fileB error:&error]);
    check(gateError(error, 516));
    check(gateDataEquals([fm contentsAtPath:fileB], @"keep"));
    error = nil;
    check(![fm copyItemAtPath:
            [kRoot stringByAppendingPathComponent:@"missing.txt"]
        toPath:[kRoot stringByAppendingPathComponent:@"c.txt"]
        error:&error]);
    check(gateError(error, 260));
    error = nil;
    check(![fm copyItemAtPath:fileA
        toPath:[kRoot stringByAppendingPathComponent:@"no-dir/c.txt"]
        error:&error]);
    check(error != nil);
    check(![fm fileExistsAtPath:
        [kRoot stringByAppendingPathComponent:@"no-dir"]]);

    // Copying a directory copies the tree.
    NSString *deepFile = [kRoot
        stringByAppendingPathComponent:@"sub/deep/nested.txt"];
    check([fm createFileAtPath:deepFile
        contents:gateText(@"nested") attributes:nil]);
    NSString *subCopy = [kRoot stringByAppendingPathComponent:@"subcopy"];
    check([fm copyItemAtPath:
            [kRoot stringByAppendingPathComponent:@"sub"]
        toPath:subCopy error:&error]);
    check(gateDataEquals([fm contentsAtPath:
        [subCopy stringByAppendingPathComponent:@"deep/nested.txt"]],
        @"nested"));

    // Move: rename lands, existing destination is 516 with
    // both sides intact, missing source is 260.
    NSString *fileC = [kRoot stringByAppendingPathComponent:@"c.txt"];
    check([fm moveItemAtPath:fileB toPath:fileC error:&error]);
    check(![fm fileExistsAtPath:fileB]);
    check(gateDataEquals([fm contentsAtPath:fileC], @"keep"));
    error = nil;
    check(![fm moveItemAtPath:fileC toPath:fileA error:&error]);
    check(gateError(error, 516));
    check(gateDataEquals([fm contentsAtPath:fileA], @"hello"));
    check(gateDataEquals([fm contentsAtPath:fileC], @"keep"));
    error = nil;
    check(![fm moveItemAtPath:
            [kRoot stringByAppendingPathComponent:@"missing.txt"]
        toPath:fileB error:&error]);
    check(gateError(error, 260));

    // Creation attributes and setAttributes round-trip
    // through attributesOfItemAtPath:, and mode 0 turns the
    // permission predicates off.
    NSString *secret = [kRoot stringByAppendingPathComponent:@"secret.txt"];
    NSDictionary *mode600 = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithUnsignedInteger:0600]
        forKey:@"NSFilePosixPermissions"];
    check([fm createFileAtPath:secret
        contents:gateText(@"s") attributes:mode600]);
    NSDictionary *attrs = [fm attributesOfItemAtPath:secret error:&error];
    check(([[attrs objectForKey:@"NSFilePosixPermissions"]
        unsignedIntegerValue] & 0777) == 0600);
    NSDictionary *mode0 = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithUnsignedInteger:0]
        forKey:@"NSFilePosixPermissions"];
    check([fm setAttributes:mode0 ofItemAtPath:secret error:&error]);
    check(![fm isReadableFileAtPath:secret]);
    check(![fm isWritableFileAtPath:secret]);
    NSDictionary *mode644 = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithUnsignedInteger:0644]
        forKey:@"NSFilePosixPermissions"];
    check([fm setAttributes:mode644 ofItemAtPath:secret error:&error]);
    check([fm isReadableFileAtPath:secret]);
    NSDictionary *dated = [NSDictionary dictionaryWithObject:
        [NSDate dateWithTimeIntervalSinceReferenceDate:100000000.0]
        forKey:@"NSFileModificationDate"];
    check([fm setAttributes:dated ofItemAtPath:secret error:&error]);
    attrs = [fm attributesOfItemAtPath:secret error:&error];
    double stamp = [[attrs objectForKey:@"NSFileModificationDate"]
        timeIntervalSinceReferenceDate];
    check(stamp > 99999998.0 && stamp < 100000002.0);
    error = nil;
    check(![fm setAttributes:mode644
        ofItemAtPath:[kRoot stringByAppendingPathComponent:@"missing.txt"]
        error:&error]);
    check(gateError(error, 260));

    // URL listing, subpaths and the enumerator agree; a
    // missing directory is nil (plus 260 where the selector
    // carries an error), never an empty collection.
    error = nil;
    NSArray *urls = [fm contentsOfDirectoryAtURL:
            [NSURL fileURLWithPath:kRoot]
        includingPropertiesForKeys:nil options:0 error:&error];
    check(error == nil);
    NSMutableArray *urlNames = [NSMutableArray array];
    for (NSUInteger i = 0; i < [urls count]; i++) {
        [urlNames addObject:[[urls objectAtIndex:i] lastPathComponent]];
    }
    check([[urlNames componentsJoinedByString:@","]
        isEqualToString:@"a.txt,c.txt,empty.txt,secret.txt,sub,subcopy"]);
    error = nil;
    check([fm contentsOfDirectoryAtURL:
            [NSURL fileURLWithPath:
                [kRoot stringByAppendingPathComponent:@"missing-dir"]]
        includingPropertiesForKeys:nil options:0 error:&error] == nil);
    check(gateError(error, 260));
    error = nil;
    NSArray *subpaths = [fm subpathsOfDirectoryAtPath:kRoot error:&error];
    check(error == nil);
    check([[subpaths componentsJoinedByString:@","]
        isEqualToString:@"a.txt,c.txt,empty.txt,secret.txt,"
            "sub,sub/deep,sub/deep/nested.txt,"
            "subcopy,subcopy/deep,subcopy/deep/nested.txt"]);
    check([[[fm subpathsAtPath:kRoot] componentsJoinedByString:@","]
        isEqualToString:[subpaths componentsJoinedByString:@","]]);
    error = nil;
    check([fm subpathsOfDirectoryAtPath:
        [kRoot stringByAppendingPathComponent:@"missing-dir"]
        error:&error] == nil);
    check(gateError(error, 260));
    check([fm subpathsAtPath:
        [kRoot stringByAppendingPathComponent:@"missing-dir"]] == nil);
    NSDirectoryEnumerator *enumerator = [fm enumeratorAtPath:kRoot];
    check(enumerator != nil);
    check([[enumerator nextObject] isEqualToString:@"a.txt"]);
    check([[[fm enumeratorAtPath:kRoot] allObjects]
        isEqualToArray:subpaths]);
    check([fm enumeratorAtPath:
        [kRoot stringByAppendingPathComponent:@"missing-dir"]] == nil);

    // File-system attributes are present and ordered.
    error = nil;
    NSDictionary *fsAttrs = [fm attributesOfFileSystemForPath:kRoot
        error:&error];
    check(error == nil);
    unsigned long long fsSize = [[fsAttrs objectForKey:@"NSFileSystemSize"]
        unsignedLongLongValue];
    unsigned long long fsFree = [[fsAttrs objectForKey:@"NSFileSystemFreeSize"]
        unsignedLongLongValue];
    check(fsSize > 0 && fsFree > 0 && fsFree <= fsSize);

    // NSData and NSString interop with manager-created files.
    NSString *interop = [kRoot stringByAppendingPathComponent:@"interop.txt"];
    check([gateText(@"via-data") writeToFile:interop atomically:YES]);
    check(gateDataEquals([fm contentsAtPath:interop], @"via-data"));
    check(gateDataEquals([NSData dataWithContentsOfFile:fileA], @"hello"));
    error = nil;
    check([[NSString stringWithContentsOfFile:fileA
        encoding:4 error:&error] isEqualToString:@"hello"]);
    check(error == nil);

    // Removal: file, missing item (260), and a whole tree.
    check([fm removeItemAtPath:interop error:&error]);
    check(![fm fileExistsAtPath:interop]);
    error = nil;
    check(![fm removeItemAtPath:interop error:&error]);
    check(gateError(error, 260));
    check([fm removeItemAtPath:subCopy error:&error]);
    check(![fm fileExistsAtPath:subCopy]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Mutate Done")];
}
- (void)linksTapped:(UIButton *)sender {
    check(sender == _linksButton);
    NSFileManager *fm = [NSFileManager defaultManager];
    NSString *fileA = [kRoot stringByAppendingPathComponent:@"a.txt"];
    id error = nil;

    // A relative symbolic link round-trips its destination
    // text, reads through to the target, and reports its
    // own type and size in attributes.
    NSString *link = [kRoot stringByAppendingPathComponent:@"link.txt"];
    check([fm createSymbolicLinkAtPath:link
        withDestinationPath:@"a.txt" error:&error]);
    check(error == nil);
    check([[fm destinationOfSymbolicLinkAtPath:link error:&error]
        isEqualToString:@"a.txt"]);
    check(gateDataEquals([fm contentsAtPath:link], @"hello"));
    BOOL isDirectory = YES;
    check([fm fileExistsAtPath:link isDirectory:&isDirectory]);
    check(isDirectory == NO);
    NSDictionary *attrs = [fm attributesOfItemAtPath:link error:&error];
    check([[attrs objectForKey:@"NSFileType"]
        isEqualToString:@"NSFileTypeSymbolicLink"]);
    check([[attrs objectForKey:@"NSFileSize"] unsignedIntegerValue] == 5);
    check([[link stringByResolvingSymlinksInPath]
        isEqualToString:fileA]);
    error = nil;
    check(![fm createSymbolicLinkAtPath:link
        withDestinationPath:@"a.txt" error:&error]);
    check(error != nil);
    error = nil;
    check([fm destinationOfSymbolicLinkAtPath:fileA error:&error] == nil);
    check(error != nil);

    // A link to a directory lists through it; a dangling
    // link does not exist but still has attributes and can
    // be removed.
    NSString *dirLink = [kRoot stringByAppendingPathComponent:@"dirlink"];
    check([fm createSymbolicLinkAtPath:dirLink
        withDestinationPath:@"sub" error:&error]);
    check([fm fileExistsAtPath:dirLink isDirectory:&isDirectory]);
    check(isDirectory == YES);
    NSArray *through = [fm contentsOfDirectoryAtPath:dirLink error:&error];
    check([[through componentsJoinedByString:@","]
        isEqualToString:@"deep"]);
    NSString *dangling = [kRoot stringByAppendingPathComponent:@"dangling"];
    check([fm createSymbolicLinkAtPath:dangling
        withDestinationPath:@"no-such-target" error:&error]);
    check(![fm fileExistsAtPath:dangling]);
    attrs = [fm attributesOfItemAtPath:dangling error:&error];
    check([[attrs objectForKey:@"NSFileType"]
        isEqualToString:@"NSFileTypeSymbolicLink"]);
    check([[fm destinationOfSymbolicLinkAtPath:dangling error:&error]
        isEqualToString:@"no-such-target"]);
    check([fm removeItemAtPath:dangling error:&error]);
    check([fm attributesOfItemAtPath:dangling error:&error] == nil);

    // Copying a link copies the link, not the target bytes.
    NSString *linkCopy = [kRoot stringByAppendingPathComponent:@"linkcopy"];
    check([fm copyItemAtPath:link toPath:linkCopy error:&error]);
    check([[fm destinationOfSymbolicLinkAtPath:linkCopy error:&error]
        isEqualToString:@"a.txt"]);

    // Hard links share the inode: reference count, file
    // number, and writes through either name agree.
    NSString *hard = [kRoot stringByAppendingPathComponent:@"hard.txt"];
    check([fm linkItemAtPath:fileA toPath:hard error:&error]);
    NSDictionary *attrsA = [fm attributesOfItemAtPath:fileA error:&error];
    NSDictionary *attrsHard = [fm attributesOfItemAtPath:hard error:&error];
    check([[attrsA objectForKey:@"NSFileReferenceCount"]
        unsignedIntegerValue] == 2);
    check([[attrsHard objectForKey:@"NSFileReferenceCount"]
        unsignedIntegerValue] == 2);
    check([[attrsA objectForKey:@"NSFileSystemFileNumber"]
        unsignedLongLongValue] ==
        [[attrsHard objectForKey:@"NSFileSystemFileNumber"]
            unsignedLongLongValue]);
    check([fm createFileAtPath:hard
        contents:gateText(@"HELLO!") attributes:nil]);
    check(gateDataEquals([fm contentsAtPath:fileA], @"HELLO!"));
    check([fm removeItemAtPath:hard error:&error]);
    attrsA = [fm attributesOfItemAtPath:fileA error:&error];
    check([[attrsA objectForKey:@"NSFileReferenceCount"]
        unsignedIntegerValue] == 1);
    check([fm createFileAtPath:fileA
        contents:gateText(@"hello") attributes:nil]);

    // Replace swaps contents and reports the resulting URL;
    // a missing replacement leaves the destination intact.
    NSString *oldFile = [kRoot stringByAppendingPathComponent:@"old.txt"];
    NSString *newFile = [kRoot stringByAppendingPathComponent:@"new.txt"];
    check([fm createFileAtPath:oldFile
        contents:gateText(@"old") attributes:nil]);
    check([fm createFileAtPath:newFile
        contents:gateText(@"new") attributes:nil]);
    NSURL *resulting = nil;
    check([fm replaceItemAtURL:[NSURL fileURLWithPath:oldFile]
        withItemAtURL:[NSURL fileURLWithPath:newFile]
        backupItemName:nil options:0
        resultingItemURL:&resulting error:&error]);
    check(gateDataEquals([fm contentsAtPath:oldFile], @"new"));
    check([[resulting path] isEqualToString:oldFile]);
    error = nil;
    check(![fm replaceItemAtURL:[NSURL fileURLWithPath:oldFile]
        withItemAtURL:[NSURL fileURLWithPath:
            [kRoot stringByAppendingPathComponent:@"missing.txt"]]
        backupItemName:nil options:0
        resultingItemURL:&resulting error:&error]);
    check(gateError(error, 260));
    check(gateDataEquals([fm contentsAtPath:oldFile], @"new"));

    // Trash removes the item; changing directory accepts
    // directories only.
    NSString *trash = [kRoot stringByAppendingPathComponent:@"trash.txt"];
    check([fm createFileAtPath:trash
        contents:gateText(@"bye") attributes:nil]);
    NSURL *trashed = nil;
    check([fm trashItemAtURL:[NSURL fileURLWithPath:trash]
        resultingItemURL:&trashed error:&error]);
    check(![fm fileExistsAtPath:trash]);
    check([fm changeCurrentDirectoryPath:kRoot]);
    check(![fm changeCurrentDirectoryPath:
        [kRoot stringByAppendingPathComponent:@"missing-dir"]]);
    check(![fm changeCurrentDirectoryPath:fileA]);

    // The whole root removes cleanly.
    check([fm removeItemAtPath:kRoot error:&error]);
    check(![fm fileExistsAtPath:kRoot]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Links Done")];
}
@end

@interface GateFileManagerAppDelegate : NSObject {
    UIWindow *_window;
    GateFileManagerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateFileManagerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateFileManagerViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateFileManagerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
