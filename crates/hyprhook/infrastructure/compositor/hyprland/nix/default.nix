{
  name = "hyprhook_infrastructure_compositor_hyprland";
  check = _: {
    inputs = [ ];
    environment = {
      HYPRLAND_INSTANCE_SIGNATURE = "absence";
    };
  };
}
