class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.15"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.15/lancet-v0.2.15-aarch64-apple-darwin.tar.gz"
      sha256 "b562a23cd287769bd5e7bade4f0fe4651e1c74c659b98fbc44f1675d140b93f3"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.15/lancet-v0.2.15-x86_64-apple-darwin.tar.gz"
      sha256 "213c3c5f898f61164b4ef1df899f88a551278dd03d7cd812356241002982e7e6"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.15/lancet-v0.2.15-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "15b363044fd163b5f7f2b2e24853be3344d7e27feaa2a43b48396d8979a91dc3"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.15/lancet-v0.2.15-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "b109cb53bc73d4db9d207eee1f2f531ee6631d6464b2316272dc9ff1876bb7a7"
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
