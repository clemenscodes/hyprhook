{
  name = "hyprhook_presentation_command_line";
  testPaths = [ "crates/hyprhook/presentation/command_line/tests" ];
  check = _: {
    inputs = [ ];
    environment = {
      HYPRLAND_INSTANCE_SIGNATURE = "absence";
    };
  };
}
