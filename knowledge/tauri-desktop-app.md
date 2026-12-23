---
question: "For a Tauri 2 desktop app with a plain TypeScript front end and a Rust native side: how do commands, capabilities and permissions restrict what the webview can call; how is a strict CSP set (including 'wasm-unsafe-eval'); which webview runs on macOS ARM64 and Linux ARM64 (WebKitGTK version needs); how are long-running commands cancelled; and how are macOS builds signed and notarized (Developer ID, notarytool, CI)?"
asked_by: the intake review (D-62, D-61, D-67, D-68, D-69)
researched: 2026-12-23
kind: research
---
# Tauri 2: command restriction, CSP, webviews, cancellation and macOS signing

Tauri 2 lets the webview call only what a capability grants to a window or webview label; permissions describe commands (and scopes). App commands registered with invoke_handler are open to all windows unless AppManifest::commands is used in build.rs. A CSP is set under app.security.csp in tauri.conf.json; Tauri adds nonces and hashes, and 'wasm-unsafe-eval' belongs in script-src when WebAssembly is used. macOS uses WKWebView (system WebKit) and Linux uses webkit2gtk (the docs name the libwebkit2gtk-4.1 development package; no minimum version number is stated). The same Linux package list is used in the official GitHub workflow on an ubuntu-22.04-arm runner for Linux ARM64. macOS builds are signed with a Developer ID Application certificate (APPLE_CERTIFICATE, APPLE_CERTIFICATE_PASSWORD, APPLE_SIGNING_IDENTITY) and notarized when Apple credentials (App Store Connect API key, or Apple ID plus app-specific password plus team ID) are set. NOT FOUND: Tauri's docs describe no built-in cancellation of a running command (no abort option in invoke's InvokeOptions, which only has headers); I found no official page for it, so I state no mechanism. NOT FOUND: a minimum WebKitGTK version for Tauri 2. The webview-versions page lists only an old, incomplete distro table (Ubuntu 22.04 = webkitgtk 2.36) and says to check the distro. Note: the prerequisites page says macOS Catalina (10.15) and later; the webview page says the system webview is used since macOS 10.10.

## Facts

- Capabilities define which permissions are granted or denied for which windows or webviews. (version Tauri 2, 2026-11-05)
  > Capabilities define which permissions are granted or denied for which windows or webviews.
  Source: https://v2.tauri.app/security/capabilities/

- Capability files are JSON or TOML files in src-tauri/capabilities; all files there are enabled by default, and once capabilities are listed in tauri.conf.json only those are used. (version Tauri 2, 2026-11-05)
  > All capabilities inside the capabilities directory are automatically enabled by default. Once capabilities are explicitly enabled in the tauri.conf.json , only these are used in the application build.
  Source: https://v2.tauri.app/security/capabilities/

- A window or webview that is in more than one capability gets the merged permissions of all of them. (version Tauri 2, 2026-11-05)
  > Windows and WebViews which are part of more than one capability effectively merge the security boundaries and permissions of all involved capabilities.
  Source: https://v2.tauri.app/security/capabilities/

- Commands registered with invoke_handler are callable by all windows and webviews unless AppManifest::commands is used in build.rs to restrict them. (version Tauri 2, 2026-11-05)
  > By default, all commands that you registered in your app (using the tauri::Builder::invoke_handler function) are allowed to be used by all the windows and webviews of the app. To change that, consider using AppManifest::commands .
  Source: https://v2.tauri.app/security/capabilities/

- By default the Tauri API is reachable only from bundled code; remote sources need a capability with a remote.urls entry. (version Tauri 2, 2026-11-05)
  > By default the API is only accessible to bundled code shipped with the Tauri App.
  Source: https://v2.tauri.app/security/capabilities/

- Security boundaries depend on window labels, not titles. (version Tauri 2, 2026-11-05)
  > The security boundaries depend on window labels ( not titles ).
  Source: https://v2.tauri.app/security/capabilities/

- Capabilities do not protect against insecure Rust code or a compromised system webview. (version Tauri 2, 2026-11-05)
  > Malicious or insecure Rust code
  Source: https://v2.tauri.app/security/capabilities/

- A permission describes privileges of commands; to grant or deny it to a window or webview it must be referenced in a capability. (version Tauri 2, 2026-07-20)
  > To grant or deny a permission to your app’s window or webview, you must reference the permission in a capability .
  Source: https://v2.tauri.app/security/permissions/

- App permissions are defined only in TOML files (src-tauri/permissions); capability files may be JSON, JSON5 or TOML. (version Tauri 2, 2026-07-20)
  > As an application developer the capability files can be written in json / json5 or toml , whereas permissions only can be defined in toml .
  Source: https://v2.tauri.app/security/permissions/

- Permission identifiers are <name>:default or <name>:<command-name>; permissions can be grouped into a permission set. (version Tauri 2, 2026-07-20)
  > Permissions can be grouped as a set under a new identifier. This is called a permission set.
  Source: https://v2.tauri.app/security/permissions/

- Commands are Rust functions annotated with #[tauri::command] and registered in a single tauri::generate_handler! call; calling invoke_handler several times keeps only the last. (version Tauri 2, 2026-12-09)
  > To register multiple commands, you cannot call invoke_handler multiple times. Only the last call will be used.
  Source: https://v2.tauri.app/develop/calling-rust/

- Async commands run on a separate async task; commands without the async keyword run on the main thread unless marked #[tauri::command(async)]. (version Tauri 2, 2026-12-09)
  > Commands without the async keyword are executed on the main thread unless defined with #[tauri::command(async)] .
  Source: https://v2.tauri.app/develop/calling-rust/

- Event access is not controlled per event by the capabilities system; the events API is controlled by the event permissions. (version Tauri 2, 2026-09-09)
  > there is no support of the capabilities system to fine grain control event data and channels.
  Source: https://v2.tauri.app/develop/calling-frontend/

- The JS Channel streams ordered messages from Rust and stays alive until the Rust Channel is dropped, so it suits long-running work. (version @tauri-apps/api 2.x, 2026-12-23)
  > The channel stays alive until the Rust Channel is dropped, so it can be used for long-running work such as download progress or log streaming.
  Source: https://v2.tauri.app/reference/javascript/api/namespacecore/

- The InvokeOptions of invoke() has only a headers property; there is no abort or cancel option (cancellation not documented). (version @tauri-apps/api 2.x, 2026-12-23)
  > Headers to send along with the IPC request.
  Source: https://v2.tauri.app/reference/javascript/api/namespacecore/

- The CSP is only enabled if it is set in the Tauri configuration file; Tauri adds nonces and hashes to bundled code at compile time. (version Tauri 2, 2026-12-23)
  > The CSP protection is only enabled if set on the Tauri configuration file.
  Source: https://v2.tauri.app/security/csp/

- When a directive has a nonce or hash, browsers ignore 'unsafe-inline' in it; dangerousDisableAssetCspModification leaves chosen directives as written. (version Tauri 2, 2026-12-23)
  > If you need 'unsafe-inline' , set dangerousDisableAssetCspModification to the directives Tauri should leave as you wrote them
  Source: https://v2.tauri.app/security/csp/

- Avoid data: and blob: in script-src, since they bypass the injected nonces and hashes. (version Tauri 2, 2026-12-23)
  > Avoid allowing data: and blob: scheme URLs in script-src like script-src data: blob: ... , this will allow attackers to bypass the protection from the nonces and hashes we inject.
  Source: https://v2.tauri.app/security/csp/

- If the frontend uses WebAssembly, add 'wasm-unsafe-eval' to script-src. (version Tauri 2, 2026-12-23)
  > When using Rust to develop your frontend, or if your frontend otherwise uses WebAssembly, remember to include 'wasm-unsafe-eval' as a script-src .
  Source: https://v2.tauri.app/security/csp/

- The CSP is configured under app.security.csp; the asset protocol and its scope are set under app.security.assetProtocol. (version Tauri 2, 2026-12-23)
  > "csp" : " default-src 'self'; img-src 'self' asset: http://asset.localhost "
  Source: https://v2.tauri.app/reference/javascript/api/namespacecore/

- macOS uses WKWebView and Linux uses webkit2gtk. (version Tauri 2, 2026-12-06)
  > Tauri uses WebKit on macOS (through WKWebView ) and Linux (through webkit2gtk ).
  Source: https://v2.tauri.app/reference/webview-versions/

- On macOS the webview is the system one, updated with OS updates; unsupported macOS versions get no WebKit updates. It is the same on Apple Silicon and Intel. (version Tauri 2, 2026-12-06)
  > It is considered a core component and is therefore updated with the regular OS updates. This means unsupported macOS versions do not receive WebKit updates.
  Source: https://v2.tauri.app/reference/webview-versions/

- The Tauri docs give no minimum WebKitGTK version; they say to check the distro. Their distro table is old and incomplete (Ubuntu 22.04 = webkitgtk 2.36). (version Tauri 2, 2026-12-06)
  > The diverse nature of the Linux ecosystem means it is very hard to compile accurate information about WebKitGTK on the various distros.
  Source: https://v2.tauri.app/reference/webview-versions/

- On Debian/Ubuntu the build dependency is libwebkit2gtk-4.1-dev (webkit2gtk-4.1 on Arch, webkit2gtk4.1-devel on Fedora). (version Tauri 2, 2026-08-20)
  > sudo apt install libwebkit2gtk-4.1-dev
  Source: https://v2.tauri.app/start/prerequisites/

- Prerequisites list macOS Catalina (10.15) and later (the webview page says the system webview is used since 10.10; the pages differ). (version Tauri 2, 2026-08-20)
  > macOS Catalina (10.15) and later
  Source: https://v2.tauri.app/start/prerequisites/

- GitHub's ubuntu-22.04-arm and ubuntu-24.04-arm runners can build Linux Arm64 apps, in public repositories. (version Tauri 2, 2026-11-28)
  > Github has released publicly available ubuntu-22.04-arm and ubuntu-24.04-arm runners. You can use these to build your app for Arm64 in public repos with the workflow example above.
  Source: https://v2.tauri.app/distribute/pipelines/github/

- The official workflow builds macOS Arm64 with --target aarch64-apple-darwin on macos-latest, and Linux Arm64 on ubuntu-22.04-arm. (version Tauri 2 / tauri-action v1, 2026-11-28)
  > This workflow will build and release your app for Windows x64, Linux x64, Linux Arm64, macOS x64 and macOS Arm64 (M1 and above).
  Source: https://v2.tauri.app/distribute/pipelines/github/

- Signing needs an Apple Developer account (paid 99$ per year, or free for testing) and an Apple device. (version Tauri 2, 2026-05-17)
  > Code signing on macOS requires an Apple Developer account which is either paid (99$ per year) or on the free plan (only for testing and development purposes).
  Source: https://v2.tauri.app/distribute/sign/macos/

- A free Apple Developer account cannot notarize. (version Tauri 2, 2026-05-17)
  > when using a free Apple Developer account, you will not be able to notarize your application and it will still show up as not verified when opening the app.
  Source: https://v2.tauri.app/distribute/sign/macos/

- Use a Developer ID Application certificate to ship outside the App Store; only the Apple Developer Account Holder can create it. (version Tauri 2, 2026-05-17)
  > Only the Apple Developer Account Holder can create Developer ID Application certificates.
  Source: https://v2.tauri.app/distribute/sign/macos/

- Locally the signing identity is set in tauri.conf.json > bundle > macOS > signingIdentity or APPLE_SIGNING_IDENTITY; list identities with security find-identity -v -p codesigning. (version Tauri 2, 2026-05-17)
  > This identity can be provided in the tauri.conf.json > bundle > macOS > signingIdentity configuration option or via the APPLE_SIGNING_IDENTITY environment variable.
  Source: https://v2.tauri.app/distribute/sign/macos/

- In CI the certificate is exported as a .p12, converted to base64 and given in APPLE_CERTIFICATE with the password in APPLE_CERTIFICATE_PASSWORD. (version Tauri 2, 2026-05-17)
  > you must export the certificate to a base64 string and configure the APPLE_CERTIFICATE and APPLE_CERTIFICATE_PASSWORD environment variables
  Source: https://v2.tauri.app/distribute/sign/macos/

- Notarization credentials are either the App Store Connect API (APPLE_API_ISSUER, APPLE_API_KEY, APPLE_API_KEY_PATH) or the Apple ID (APPLE_ID, APPLE_PASSWORD app-specific password, APPLE_TEAM_ID). (version Tauri 2, 2026-05-17)
  > Set the APPLE_PASSWORD environment variable to an app-specific password for your Apple account. Set the APPLE_TEAM_ID environment variable to your Apple Team ID.
  Source: https://v2.tauri.app/distribute/sign/macos/

- The App Store Connect private key can be downloaded only once. (version Tauri 2, 2026-05-17)
  > Download the private key, which can only be done once and is only visible after a page reload
  Source: https://v2.tauri.app/distribute/sign/macos/

- Notarization is required with a Developer ID Application certificate; stapling can be skipped with --skip-stapling. (version Tauri 2, 2026-05-17)
  > Notarization is required when using a Developer ID Application certificate.
  Source: https://v2.tauri.app/distribute/sign/macos/

- Ad-hoc signing uses the pseudo-identity "-" and still requires users to allow the app in Privacy & Security settings. (version Tauri 2, 2026-05-17)
  > Ad-hoc code signing does not prevent MacOS from requiring users to whitelist the installation in their Privacy & Security settings .
  Source: https://v2.tauri.app/distribute/sign/macos/

- The docs show no use of the notarytool command by name; Tauri runs notarization itself from the env vars. The docs do not say which Apple tool it calls. (version Tauri 2, 2026-05-17)
  > To notarize your application, you must provide credentials for Tauri to authenticate with Apple.
  Source: https://v2.tauri.app/distribute/sign/macos/

## Terms

- **tauri-action**: Official GitHub Action (tauri-apps/tauri-action) that runs tauri build and creates a release. (https://v2.tauri.app/distribute/pipelines/github/)
- **dangerousDisableAssetCspModification**: Tauri config option listing CSP directives Tauri must not change with nonces or hashes. (https://v2.tauri.app/security/csp/)
- **assetProtocol**: Tauri config (app.security.assetProtocol) that enables the asset: protocol and its file scope. (https://v2.tauri.app/reference/javascript/api/namespacecore/)
- **app-specific password**: Apple ID password for one app, given as APPLE_PASSWORD for notarization. (https://v2.tauri.app/distribute/sign/macos/)
