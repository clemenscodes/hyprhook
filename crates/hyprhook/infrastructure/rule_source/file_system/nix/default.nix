{
  name = "hyprhook_infrastructure_rule_source_file_system";
  testPaths = [ "crates/hyprhook/infrastructure/rule_source/file_system/tests" ];
  check =
    { test-processes }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${test-processes}/bin/test-processes";
      };
    };
}
