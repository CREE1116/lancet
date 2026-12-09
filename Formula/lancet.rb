class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.19"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.19/lancet-v0.2.19-aarch64-apple-darwin.tar.gz"
      sha256 "78c694c38218ce237f73bfd7b06231ab2b08cd0a4efd2a88cea44cf6b450fcde"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.19/lancet-v0.2.19-x86_64-apple-darwin.tar.gz"
      sha256 "191d8db029dee2aee42e3d4c0887f9373a52ef62ea1c1c18ba6ad5fc35346cd2"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.19/lancet-v0.2.19-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "e3ed0bffe135f84693a0cddd4edc7ab52d937598b36ad8c14e07f75c6a5e7830"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.19/lancet-v0.2.19-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "0f26070840b772293acb7cdf29c44c976f3e5ab11f47911ac44f4cbe80599d2d"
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
