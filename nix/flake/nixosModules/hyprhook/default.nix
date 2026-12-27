{ self }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (pkgs.stdenv.hostPlatform) system;
  settings = config.services.hyprhook;

  patternOption =
    { example, description }:
    lib.mkOption {
      inherit example description;
      type = lib.types.nullOr lib.types.str;
      default = null;
    };

  commandOption =
    { event, example }:
    lib.mkOption {
      inherit example;
      type = lib.types.nullOr (lib.types.listOf lib.types.str);
      default = null;
      description = "Command to run when a matching window ${event}. First element is the binary, the rest are args.";
    };

  ruleType = lib.types.submodule {
    options = {
      class = patternOption {
        example = "gamescope";
        description = ''
          Regex matched against the window class.
          Omit to match any class.
        '';
      };

      title = patternOption {
        example = "Counter-Strike 2";
        description = ''
          Regex matched against the window title.
          Omit to match any title. AND-ed with class.
        '';
      };

      on_open = commandOption {
        event = "is created";
        example = [
          "obs-cli"
          "start-recording"
        ];
      };

      on_close = commandOption {
        event = "is destroyed";
        example = [
          "obs-cli"
          "stop-recording"
        ];
      };

      on_focus = commandOption {
        event = "gains focus";
        example = [
          "hyprctl"
          "dispatch"
          "submap"
          "gaming"
        ];
      };

      on_unfocus = commandOption {
        event = "loses focus";
        example = [
          "hyprctl"
          "dispatch"
          "submap"
          "reset"
        ];
      };
    };
  };

  serializeRule =
    rule:
    lib.filterAttrs (_: value: value != null && value != [ ]) {
      inherit (rule)
        class
        title
        on_open
        on_close
        on_focus
        on_unfocus
        ;
    };

  configurationFile = (pkgs.formats.toml { }).generate "hyprhook.toml" {
    rule = map serializeRule settings.rules;
  };

  configuredPackage = pkgs.symlinkJoin {
    name = "hyprhook";
    paths = [ settings.package ];
    nativeBuildInputs = [ pkgs.makeWrapper ];
    postBuild = ''
      wrapProgram "$out/bin/hyprhook" \
        --add-flags "--config ${configurationFile}"
    '';
  };
in
{
  options.services.hyprhook = {
    enable = lib.mkEnableOption "hyprhook Hyprland window lifecycle hook runner";

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${system}.hyprhook;
      defaultText = lib.literalExpression "inputs.hyprhook.packages.\${system}.hyprhook";
      description = "The hyprhook package to use.";
    };

    finalPackage = lib.mkOption {
      type = lib.types.package;
      readOnly = true;
      description = ''
        The hyprhook binary pre-configured with the generated TOML config.
        Launch from Hyprland:

          exec-once = ''${config.services.hyprhook.finalPackage}/bin/hyprhook
      '';
    };

    rules = lib.mkOption {
      type = lib.types.listOf ruleType;
      default = [ ];
      description = ''
        Window hook rules. Each entry matches windows by class and/or title
        (both are regexes, AND-ed) and runs commands on lifecycle events.
        Each command specifies a binary and optional args separately.
      '';
      example = [
        {
          class = "gamescope";
          title = "Counter-Strike 2";
          on_focus = [ "cs2-mode-start" ];
          on_unfocus = [ "cs2-mode-stop" ];
          on_open = [
            "obs-cli"
            "start-recording"
          ];
          on_close = [
            "obs-cli"
            "stop-recording"
          ];
        }
      ];
    };
  };

  config = lib.mkIf settings.enable {
    services.hyprhook.finalPackage = configuredPackage;
    environment.systemPackages = [ configuredPackage ];
  };
}
