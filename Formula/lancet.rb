class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.7"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.7/lancet-v0.2.7-aarch64-apple-darwin.tar.gz"
      sha256 "de5380cd83fce099a651b984b06e98b4857329dc6bf723f7ce0eacefa40bd89c"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.7/lancet-v0.2.7-x86_64-apple-darwin.tar.gz"
      sha256 "6073bb72b18956ba99bb7ea026791d3ecbbe2981bf48b186b9fb2413fe1511ff"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.7/lancet-v0.2.7-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "0294b69725fe7cd7fe6148fe2f1fd1d6c97c42d60c83f4f6191ee2646914e01e"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.7/lancet-v0.2.7-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "03e2887dc4ed39d4474ea9b037d9792a8ec6ea83cc6a0f492003241003760c62"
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
