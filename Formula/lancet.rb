class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.10"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.10/lancet-v0.2.10-aarch64-apple-darwin.tar.gz"
      sha256 "5806637c0ff974492ac2f129c73bc3b9ed0a4851c8e809a033cd8ffe27a979f9"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.10/lancet-v0.2.10-x86_64-apple-darwin.tar.gz"
      sha256 "15a5a5e4f72cf808090554ebfd9d31849a9bf1cf2a6b187d700e06ca39fe9083"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.10/lancet-v0.2.10-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "c478974100975144d341118f63e42c7ef0dbdb087628d4f6439e10b6241f0d3e"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.10/lancet-v0.2.10-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "4cf265475a09d5f6cc3f478537a1b456ccf715125c31cb846bf63502420226d3"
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
