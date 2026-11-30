class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.4"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.4/lancet-v0.2.4-aarch64-apple-darwin.tar.gz"
      sha256 "9752e9528be0c85ed43cf9ce5a5b09b046fdaee1b0709285f8cb8e724fb6604f"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.4/lancet-v0.2.4-x86_64-apple-darwin.tar.gz"
      sha256 "19e4d3c710908cabe516e36d31342cb398755fc918f89d5acf6e238cc3b784d8"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.4/lancet-v0.2.4-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "c8db8b248c85680a9b5f78995b9e9631b9ca4bc7c7ca5e2623f6096e66847e0d"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.4/lancet-v0.2.4-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "7e10e81f09f11ec95d802b612e5a63aa237cf7e4271a496b5a73b5afc5eb2732"
    end
  end

  def install
    if build.head?
      system "cargo", "install", *std_cargo_args
    else
      bin.install "lancet"
      doc.install "README.md", "LICENSE-MIT", "LICENSE-APACHE"
    end
    generate_completions_from_executable(bin/"lancet", "completions")
  end

  test do
    assert_match "lancet", shell_output("#{bin}/lancet --version")
  end
end
