class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.2"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.2/lancet-v0.2.2-aarch64-apple-darwin.tar.gz"
      sha256 "ac05e6cbd208122450599b98677f8eee4dc7e530bfa71748cabb2b638334b458"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.2/lancet-v0.2.2-x86_64-apple-darwin.tar.gz"
      sha256 "0fd744bd2745bc88cafcf8f8dc538dc78573701fe6abf1e253a5c6a26b55d196"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.2/lancet-v0.2.2-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "f3e2a5a7d68d9db683775271c512c260961ea4487583d311206165e7cab7081f"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.2/lancet-v0.2.2-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "5686a3a9c1a3a3829583fbc4f0af3a1f53c4c8b2ef8332fc4561da4669480de2"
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
