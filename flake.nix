{
    description = "Rust experiments";

    inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";

    outputs = { self, nixpkgs }: let mapListToAttrs = (list: fn: builtins.listToAttrs (map (k: { name = k; value = fn k; }) list)); in {
        devShells = mapListToAttrs [
            "x86_64-linux"
            "aarch64-linux"
            "x86_64-darwin"
            "aarch64-darwin"
        ] (sys: let pkgs = nixpkgs.legacyPackages.${sys}; in {
            default = pkgs.mkShell {
                nativeBuildInputs = with pkgs; [ cargo rustc ];
            };
        });
    };
}

