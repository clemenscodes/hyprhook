{
  name = "hyprhook_infrastructure_hook_queue_tokio";
  check =
    { gates }:
    {
      inputs = [ ];
      environment = {
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER = "${gates}/bin/gates test";
      };
    };
}
