class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.6"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.6/lancet-v0.2.6-aarch64-apple-darwin.tar.gz"
      sha256 "671163b7b21fd62ea37300b610e80613471babcc37a4f101002015b41349308c"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.6/lancet-v0.2.6-x86_64-apple-darwin.tar.gz"
      sha256 "df92fabb53ac82746c8e25ed02c17a0678f4460ca66cf42c4a049b5dfc828982"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.6/lancet-v0.2.6-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "7a7e48c768be22d90c54ae60aff1828a73bd0d044dca1fde2a410a71e38b161c"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.6/lancet-v0.2.6-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "59645c8902eb4ccc220b865a4263af57179853ae1cbb7fccc0a5b8eef605ca36"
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
