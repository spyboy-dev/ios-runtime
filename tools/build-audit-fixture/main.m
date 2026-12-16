#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
#import "TestKit.h"

@interface AuditThing : NSObject
@property (nonatomic, strong) UILabel *label;
- (int)runAudit;
@end

@implementation AuditThing
- (int)runAudit {
    self.label = [[UILabel alloc] init];
    [self.label setText:@"audit"];
    TestKitGreeter *greeter = [[TestKitGreeter alloc] init];
    NSString *text = [greeter greeting];
    return testkit_answer() == 42 && [text length] == 18 ? 42 : 0;
}
@end

int main(int argc, char *argv[]) {
    AuditThing *thing = [[AuditThing alloc] init];
    return [thing runAudit] == 42 ? 0 : 1;
}
