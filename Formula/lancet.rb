class Lancet < Formula
  desc "Find, read, and change code and documents — on one coordinate system, at index speed"
  homepage "https://github.com/CREE1116/lancet"
  version "0.2.11"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/CREE1116/lancet.git", branch: "main"
  depends_on "rust" => :build if build.head?

  on_macos do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.11/lancet-v0.2.11-aarch64-apple-darwin.tar.gz"
      sha256 "baf19c8cc2539a79ca4a4563392b4991220c9bf44d7fafa4eb300f1e2902ee17"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.11/lancet-v0.2.11-x86_64-apple-darwin.tar.gz"
      sha256 "7c8f101e30550b11498959a70cd3a33d8d24ab08d33065ff5ad65045c589953d"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.11/lancet-v0.2.11-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "b634613c35044ffea76dc08cf18b1749d8009bea805fa4114cf7e35477bfd0c5"
    end
    on_intel do
      url "https://github.com/CREE1116/lancet/releases/download/v0.2.11/lancet-v0.2.11-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "5557b8914a0b6998e8152a66a3d6564e8d1e587d53be3ff98b52cbf9c4cc1c3b"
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
