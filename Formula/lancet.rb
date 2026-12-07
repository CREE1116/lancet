class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.14"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.14/lancet-v0.2.14-aarch64-apple-darwin.tar.gz"
      sha256 "878aa713760fb32084a5f58193e5353d58977c38dd4afb9016f120effc357171"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.14/lancet-v0.2.14-x86_64-apple-darwin.tar.gz"
      sha256 "242dac4bd4b9abb20f051a5bb2b380d478b8efd2f08a7447cdc6d0f580886ece"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.14/lancet-v0.2.14-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "202142f4c08ed55f813e5639597c1cc263320ac9d645718d086e6ae645daa24e"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.14/lancet-v0.2.14-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "d17c946c292f4f73de8dd9117f12d6ea24ad17b6f6b240b24b607bd79293752a"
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
