{
  name = "hyprhook_presentation_command_line";
  testPaths = [ "crates/hyprhook/presentation/command_line/tests" ];
  check =
    { gates }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${gates}/bin/gates test";
        HYPRLAND_INSTANCE_SIGNATURE = "absence";
      };
    };
}
