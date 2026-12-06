class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.12"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.12/lancet-v0.2.12-aarch64-apple-darwin.tar.gz"
      sha256 "08ae9fb8202cfb289c74feb5d602bbc2dc222fda2f263e6617b388b303768953"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.12/lancet-v0.2.12-x86_64-apple-darwin.tar.gz"
      sha256 "155f1664922b9ae63e21786325316bdbffa315a2f2f5fe43e56a5889e2b4c260"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.12/lancet-v0.2.12-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "9ad220ef8bb6a66e5c42981303863be80bee1a99bca6b892d5a6f134acb92dc8"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.12/lancet-v0.2.12-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "e6066c23f8bf23dfb2363c7d0670a4da2760a36ba0b5791b54c59f6c7251e8e0"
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
