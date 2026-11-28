# Kai for macOS, through Homebrew: the Kai desktop with Kiri's engine inside.
#
#   brew tap vinaycharlie01/kai https://github.com/vinaycharlie01/kiri
#   brew install --cask kai
#
#   brew uninstall --cask kai          # the app; your containers and images stay
#   brew uninstall --zap --cask kai    # the app and all engine data
#
# The DMG comes from the newest `kai-v*` release, which the Kai macOS app
# workflow (.github/workflows/kai-macos.yml) builds and publishes.
cask "kai" do
  version :latest
  # The release asset changes with every release; the download is over HTTPS
  # from this repository's own releases.
  sha256 :no_check

  url "https://github.com/vinaycharlie01/kiri/releases/latest/download/Kai-arm64.dmg"
  name "Kai"
  desc "Native desktop for AI agents and containers, with Kiri's engine built in"
  homepage "https://github.com/vinaycharlie01/kiri/tree/main/desktop"

  depends_on arch: :arm64
  depends_on macos: ">= :sonoma"

  app "Kai.app"
  # Kiri's command line, from inside the app (`kiri run`, `kiri ps`, …).
  binary "#{appdir}/Kai.app/Contents/MacOS/kiri"

  # Builds are not notarized by Apple yet: without this, macOS refuses to
  # open the app until it is allowed in System Settings › Privacy & Security.
  postflight do
    system_command "/usr/bin/xattr",
                   args:         ["-dr", "com.apple.quarantine", "#{appdir}/Kai.app"],
                   must_succeed: false
  end

  # Quit Kai, then stop the engine it started (it keeps running after Kai
  # quits). On SIGTERM the engine stops its containers' VM and unmounts ~/Kiri.
  uninstall quit:   "dev.kai.desktop",
            script: {
              executable:   "/usr/bin/pkill",
              args:         ["-TERM", "-f", "Kai.app/Contents/MacOS/kiri daemon"],
              must_succeed: false,
            }

  # `--zap`: everything the engine keeps. Kiri.app uses the same places, so
  # this also clears a separately installed Kiri's containers and images.
  zap trash: [
        "~/.kiri",
        "~/Library/Application Support/Kiri",
      ],
      rmdir: "~/Kiri"

  caveats <<~EOS
    Open Kai from Applications: it starts its container engine by itself.
    `kiri` is on your PATH, e.g. `kiri run -d --name web -p 8080:80 nginx`.

    `brew uninstall --cask kai` keeps your containers, images and volumes;
    `brew uninstall --zap --cask kai` removes them too.
  EOS
end
