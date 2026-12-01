class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.8"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.8/lancet-v0.2.8-aarch64-apple-darwin.tar.gz"
      sha256 "ae025fc0531b8bb72d6a1573f8b8fa9edf539490a7b1c7dc606e2c6c4885533b"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.8/lancet-v0.2.8-x86_64-apple-darwin.tar.gz"
      sha256 "4a148f80a2462061ca0414b34c9c73399ff2a5b9057dea00e442c3330a9438e9"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.8/lancet-v0.2.8-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "4591378cc566f4e2e53b6c9076b48626f7a43c6900b46aa4e08b4ef6bb884458"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.8/lancet-v0.2.8-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "b5c3ae5fc8a0a79b33caa5fb8bcf094699901d4e26792aa9e87c56e3141cfa04"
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
