---
question: "How are Tauri 2 desktop apps tested end to end: tauri-driver with WebDriver on Linux (WebKitWebDriver) and Windows, its status on macOS, running headless on Linux aarch64 in CI, and mocking Tauri IPC so that Playwright can test the front end in Chromium and WebKit?"
asked_by: the intake review (D-59 IDE e2e tests after the Q-29 answer)
researched: 2026-12-23
kind: research
---
# End-to-end testing of Tauri 2 desktop apps: tauri-driver, CI, IPC mocking, Playwright

Tauri 2 documents WebDriver testing two ways. The recommended route is WebdriverIO with @wdio/tauri-service, which works on Windows, Linux and macOS and uses an embedded WebDriver server by default, which is how macOS is supported. Driving tauri-driver directly works only on Windows (Microsoft Edge Driver) and Linux (WebKitWebDriver); macOS has no WKWebView driver tool. On Linux CI the docs run tests under xvfb-run, a fake display. Tauri's own mocking is @tauri-apps/api/mocks (mockIPC), shown with Vitest and jsdom. Playwright can inject a mock with page.addInitScript(). I found no Tauri page that describes the Playwright setup, so that combination is not documented here. I also found nothing about Linux aarch64 CI (runner images, webkit2gtk-driver on arm64): the Tauri CI page only shows ubuntu-latest and windows-latest. Chromium and WebKit under Playwright were not covered by any page I read.

## Facts

- The recommended way to run WebDriver tests on Tauri is WebdriverIO with @wdio/tauri-service, which works on Windows, Linux and macOS. (version Tauri 2, 2026-11-25)
  > The recommended way to use it with Tauri is WebdriverIO and the @wdio/tauri-service , which works on Windows, Linux, and macOS .
  Source: https://v2.tauri.app/develop/tests/webdriver/

- By default the WebdriverIO service runs an embedded WebDriver server inside the app, and this is how macOS is supported. (version Tauri 2, 2026-11-25)
  > By default the service runs an embedded WebDriver server inside your app, so no external driver is needed on any platform — and this is how macOS is supported.
  Source: https://v2.tauri.app/develop/tests/webdriver/

- The service can also use tauri-driver on Windows and Linux. CrabNebula's fork of tauri-driver covers all platforms, and macOS needs a paid API key. (version Tauri 2, 2026-11-25)
  > It can also drive the platform’s native WebDriver through tauri-driver on Windows and Linux, or CrabNebula ’s cross-platform fork of tauri-driver on all platforms (a paid API key is required for macOS).
  Source: https://v2.tauri.app/develop/tests/webdriver/

- The embedded provider needs the plugin tauri-plugin-wdio-webdriver, which the external and crabnebula providers do not need. (version Tauri 2, 2026-11-25)
  > tauri-plugin-wdio-webdriver runs the embedded WebDriver server. It’s required for the embedded provider (the default)
  Source: https://v2.tauri.app/develop/tests/webdriver/

- The plugin tauri-plugin-wdio enables backend access: browser.tauri.execute(), command (IPC) mocking and log capture. (version Tauri 2, 2026-11-25)
  > tauri-plugin-wdio enables backend access including: browser.tauri.execute() , command (IPC) mocking, and log capture.
  Source: https://v2.tauri.app/develop/tests/webdriver/

- The WebdriverIO service has a browser mode that runs the Tauri frontend in plain Chrome against a Vite dev server, with no Tauri binary, driver or plugin. It intercepts invoke() calls so commands can be mocked. (version Tauri 2, 2026-11-25)
  > For fast, renderer-only tests there is also a browser mode that runs your Tauri frontend in plain Chrome against a Vite dev server — no Tauri binary, driver, or plugin required. It intercepts invoke() calls so you can mock commands and assert on their arguments with the same WDIO API.
  Source: https://v2.tauri.app/develop/tests/webdriver/

- Driving tauri-driver directly supports only Windows and Linux on desktop. macOS has no WKWebView driver tool. (version Tauri 2, 2026-06-29)
  > When driving tauri-driver directly, only Windows and Linux are supported on desktop, as macOS has no WKWebView driver tool available.
  Source: https://v2.tauri.app/develop/tests/webdriver/manual-setup/

- The overview page repeats that direct tauri-driver use is limited to Windows and Linux, and that macOS needs the service's embedded WebDriver server. (version Tauri 2, 2026-11-25)
  > Driven directly, only Windows and Linux are supported on desktop, as macOS has no WKWebView driver tool available (use the service’s embedded WebDriver server for macOS).
  Source: https://v2.tauri.app/develop/tests/webdriver/

- tauri-driver is installed with cargo install tauri-driver --locked. (version Tauri 2, 2026-06-29)
  > cargo install tauri-driver --locked
  Source: https://v2.tauri.app/develop/tests/webdriver/manual-setup/

- tauri-driver uses the platform's native WebDriver server, so each platform has its own requirements. (version Tauri 2, 2026-06-29)
  > Because we currently utilize the platform’s native WebDriver server, there are some requirements for running tauri-driver on supported platforms.
  Source: https://v2.tauri.app/develop/tests/webdriver/manual-setup/

- On Linux tauri-driver uses WebKitWebDriver. Some distributions ship it with the WebKit package, and Debian-based ones have the separate package webkit2gtk-driver. (version Tauri 2, 2026-06-29)
  > We use WebKitWebDriver on Linux platforms.
  Source: https://v2.tauri.app/develop/tests/webdriver/manual-setup/

- The docs suggest checking for the binary with which WebKitWebDriver. The Debian-family package is webkit2gtk-driver. (version Tauri 2, 2026-06-29)
  > Other platforms may have a separate package for them, such as webkit2gtk-driver on Debian-based distributions.
  Source: https://v2.tauri.app/develop/tests/webdriver/manual-setup/

- On Windows the Microsoft Edge Driver version must match the installed Edge version, or the suite may hang while connecting. (version Tauri 2, 2026-06-29)
  > If the two versions do not match, you may experience your WebDriver testing suite hanging while trying to connect.
  Source: https://v2.tauri.app/develop/tests/webdriver/manual-setup/

- tauri-driver looks for msedgedriver.exe on the PATH. The --native-driver option points it at another location. (version Tauri 2, 2026-06-29)
  > tauri-driver looks for that binary in the $PATH so make sure it’s either available on the path or use the --native-driver option on tauri-driver .
  Source: https://v2.tauri.app/develop/tests/webdriver/manual-setup/

- iOS and Android work through Appium 2, but the process is not streamlined. (version Tauri 2, 2026-06-29)
  > iOS and Android work through Appium 2, but the process is not currently streamlined.
  Source: https://v2.tauri.app/develop/tests/webdriver/manual-setup/

- In the Tauri CI guide the Linux WebDriver tests run on a fake display. (version Tauri 2, 2025-08-30)
  > The WebDriver tests are executed on Linux by creating a fake display.
  Source: https://v2.tauri.app/develop/tests/webdriver/ci/

- The GitHub Actions example installs libwebkit2gtk-4.1-dev, libayatana-appindicator3-dev, webkit2gtk-driver and xvfb on ubuntu-latest, and runs the tests with xvfb-run yarn test. (version Tauri 2, 2025-08-30)
  > we run it through `xvfb-run` (the dependency we installed earlier) to have a fake # display server which allows our application to run headless without any changes to the code
  Source: https://v2.tauri.app/develop/tests/webdriver/ci/

- The CI example's matrix covers ubuntu-latest and windows-latest only. Neither macOS nor Linux aarch64 appears. (version Tauri 2, 2025-08-30)
  > platform : [ ubuntu-latest , windows-latest ]
  Source: https://v2.tauri.app/develop/tests/webdriver/ci/

- The CI example installs the Edge driver on Windows with msedgedriver-tool, which keeps its version in step with Edge. (version Tauri 2, 2025-08-30)
  > # install a matching Microsoft Edge Driver version using msedgedriver-tool
  Source: https://v2.tauri.app/develop/tests/webdriver/ci/

- The tauri-driver version is independent of other Tauri versions. (version tauri-driver, 2025-08-30)
  > note: the tauri-driver version is independent of any other Tauri versions
  Source: https://v2.tauri.app/develop/tests/webdriver/ci/

- The CI page says GitHub Actions can also run WebDriver tests on Windows, where no fake display is needed. (version Tauri 2, 2025-08-30)
  > Some CI systems such as GitHub Actions also support running WebDriver tests on Windows.
  Source: https://v2.tauri.app/develop/tests/webdriver/ci/

- Tauri's @tauri-apps/api/mocks module provides tools for a fake Tauri environment in frontend tests. (version Tauri 2, 2026-12-11)
  > The @tauri-apps/api/mocks module provides some helpful tools to make this easier for you:
  Source: https://v2.tauri.app/develop/tests/mocking/

- mockIPC intercepts IPC requests. The docs examples use Vitest, but any frontend test library works. (version Tauri 2, 2026-12-11)
  > Tauri provides the mockIPC function to intercept IPC requests.
  Source: https://v2.tauri.app/develop/tests/mocking/

- Mocks must be cleared after each test with clearMocks(). (version Tauri 2, 2026-12-11)
  > Remember to clear mocks after each test run to undo mock state changes between runs!
  Source: https://v2.tauri.app/develop/tests/mocking/

- mockIPC fakes invoke under the mock runtime, and no real webview or Rust backend runs. For end-to-end mocking the page points to browser.tauri.mock() in @wdio/tauri-service. (version Tauri 2, 2026-12-11)
  > mockIPC fakes invoke under the mock runtime — no real webview or Rust backend runs.
  Source: https://v2.tauri.app/develop/tests/mocking/

- The mockIPC example sets window.crypto.getRandomValues, because jsdom has no WebCrypto implementation. (version Tauri 2, 2026-12-11)
  > // jsdom doesn't come with a WebCrypto implementation
  Source: https://v2.tauri.app/develop/tests/mocking/

- Since @tauri-apps/api 2.7.0, mockIPC can partly mock events with the shouldMockEvents option. emitTo and emit_filter are not supported. (version 2.7.0, 2026-12-11)
  > emitTo and emit_filter are not supported yet.
  Source: https://v2.tauri.app/develop/tests/mocking/

- mockWindows() fakes only the existence of windows (labels), not their properties. (version Tauri 2, 2026-12-11)
  > mockWindows() only fakes the existence of windows but no window properties.
  Source: https://v2.tauri.app/develop/tests/mocking/

- Playwright documents page.addInitScript() as the way to set up mocks before the page starts loading. A Tauri IPC mock would be installed this way, but no page I read gives a Tauri-specific recipe. (version Playwright (current docs), 2026-12-23)
  > The easiest way to achieve that is to call page.addInitScript() :
  Source: https://playwright.dev/docs/mock-browser-apis

- Playwright's page.exposeFunction() passes messages from the page back to the test code, so a mock can record which calls were made. (version Playwright (current docs), 2026-12-23)
  > page.exposeFunction() may come in handy for passing message from the page back to the test code:
  Source: https://playwright.dev/docs/mock-browser-apis

## Terms

- **tauri-driver**: Cross-platform WebDriver wrapper that Tauri provides, driving the platform's native WebDriver server (WebKitWebDriver on Linux, Edge Driver on Windows). (https://v2.tauri.app/develop/tests/webdriver/manual-setup/)
- **WebKitWebDriver**: WebKit's WebDriver server binary that tauri-driver uses on Linux; Debian packages it as webkit2gtk-driver. (https://v2.tauri.app/develop/tests/webdriver/manual-setup/)
- **msedgedriver**: Microsoft Edge Driver binary that tauri-driver looks for on the PATH on Windows; its version must match Edge. (https://v2.tauri.app/develop/tests/webdriver/manual-setup/)
- **msedgedriver-tool**: Tool that downloads the Edge Driver version matching the installed Edge. (https://v2.tauri.app/develop/tests/webdriver/manual-setup/)
- **@wdio/tauri-service**: WebdriverIO service for Tauri apps, the recommended WebDriver route; it can run an embedded WebDriver server, so it also works on macOS. (https://v2.tauri.app/develop/tests/webdriver/)
- **xvfb-run**: Runs a command under a fake X display (Xvfb), so a Tauri app can run headless on Linux CI. (https://v2.tauri.app/develop/tests/webdriver/ci/)
- **mockIPC**: Function in @tauri-apps/api/mocks that intercepts IPC requests from the frontend. (https://v2.tauri.app/develop/tests/mocking/)
- **mockWindows**: Function in @tauri-apps/api/mocks that creates fake window labels. (https://v2.tauri.app/develop/tests/mocking/)
- **clearMocks**: Function in @tauri-apps/api/mocks that undoes mock state; call it after each test. (https://v2.tauri.app/develop/tests/mocking/)
- **addInitScript**: Playwright page method that runs a script before the page's own scripts, used to set up mocks early. (https://playwright.dev/docs/mock-browser-apis)
