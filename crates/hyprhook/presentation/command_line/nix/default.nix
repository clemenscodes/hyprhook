{
  name = "hyprhook_presentation_command_line";
  testPaths = [ "crates/hyprhook/presentation/command_line/tests" ];
  check =
    { test-processes }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${test-processes}/bin/test-processes";
        HYPRLAND_INSTANCE_SIGNATURE = "absence";
      };
    };
}
