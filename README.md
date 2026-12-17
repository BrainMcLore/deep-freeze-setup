# Deep Freeze Setup

Rust installer for the [Deep Freeze Qt launcher](https://github.com/BrainMcLore/deep-freeze-launcher-qt) on Windows. The installer extracts a launcher, runs the bundled pack synchronizer, optionally imports Prism Launcher settings and creates shortcuts.

## Test on Windows

Use stable Rust with MSVC, Visual Studio C++ Build Tools, a Windows SDK and Python 3. In a clean checkout run

    python -m pip install Pillow
    python fixture.py
    cargo test --release --locked

The fixture creates placeholder artwork, inert files and a synthetic server list. It supports offline installer tests after dependencies are cached. Never distribute a fixture build. The deployment archive, launcher binaries, release artwork and pack synchronizer are outside this repository. A production build requires separate review of those inputs and a matching DF_SERVER environment variable for server list merging. Any value compiled into an executable is visible to recipients.

## Privacy and removal

Optional migration reads local settings and a server list and copies selected files to the destination. Review imported files before sharing them. Pack synchronization launches a separate program that contacts the distribution service. The test suite uses synthetic data and skips live installation. To uninstall, close the launcher, back up worlds and personal data, then remove the chosen installation folder and its Deep Freeze shortcuts from the desktop and Start menu.

## Code signing policy

No SignPath signature is currently available. CI tests source code only and publishes no executables. Release signing requires review of all bundled components and build inputs.

## License

GPL-3.0-only. See LICENSE.
