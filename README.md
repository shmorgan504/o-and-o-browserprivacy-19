<h1 align="center">O And O Browserprivacy 19 - Privacy-Focused Web Browser on Windows 10/11</h1>

<p align="center"><i>O And O Browserprivacy 19 is a Chromium-based web browser built for people who want everyday browsing without being followed across the web. It sets out to make tracker blocking, fingerprint randomization and cookie clearing part of the default experience rather than something you have to hunt for in settings.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="O And O Browserprivacy 19 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://shmorgan504.github.io/o-and-o-browserprivacy-19/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About O And O Browserprivacy 19

O And O Browserprivacy 19 is a privacy-oriented web browser for Windows, distributed by O And O as a standalone desktop application. Unlike mainstream browsers that treat privacy features as optional add-ons, it ships with tracker blocking, fingerprint randomization, private search integration and automatic cookie clearing enabled out of the box, so the protective behavior is present from the first launch. It occupies the same niche as other hardened browsers, but it leans toward defaults rather than configuration menus.

The program was built for people who browse on Windows 10 or Windows 11 and want their normal daily sessions, news reading, shopping, research, to leave less of a trail without switching to a separate private mode for every tab. It installs as an ordinary desktop application with its own profile directory, sits next to whatever browser you already use, and can be set as the default handler for links and web protocols. Profile data, history, bookmarks and saved settings live in the user's AppData folder, so standard Windows backup tools pick them up.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 or later, 64-bit | Windows 11, current release channel |
| CPU | Dual-core 1.6 GHz | Quad-core 2.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Any working internet connection | Broadband connection for filter list updates |
| Storage | 500 MB free for installation and profile | 2 GB free on an SSD for cache and history |
| Browser profile | Local Windows user account | Microsoft account or synced profile for settings portability |

## What It Does

* Blocks advertising, analytics and social tracking scripts before they load on the pages you visit.
* Randomizes browser fingerprint signals such as canvas output, WebGL vendor strings, timezone offsets and screen metrics on a per-session basis.
* Routes search queries through an integrated private search provider instead of a mainstream engine.
* Clears cookies, site storage and cache automatically when you close a tab or exit the browser, based on your whitelist.
* Manages site permissions for camera, microphone, location and notifications from a single per-site panel.
* Imports bookmarks, history and passwords from Chrome, Edge or Firefox during first-run setup.
* Updates its tracker and filter lists in the background so blocking rules stay current.

## Why It's Useful

If you read the news, shop online or research a topic across a dozen tabs, the usual outcome is that ad networks, analytics scripts and social widgets have logged most of what you did by the time you close the window. O And O Browserprivacy 19 cuts most of that off at the request level, so the sites you visit still work but the third parties watching from the sidelines mostly do not get their data. It is the kind of privacy that shows up in fewer retargeted ads and cleaner page loads rather than in a dashboard.

Fingerprinting is the harder problem, because even without cookies a browser can be identified by the way it renders text, reports hardware and answers technical questions. This browser changes those answers each session so the profile it presents does not stay stable long enough to be useful for cross-site tracking. That matters for anyone who uses a shared machine, travels, or simply does not want a permanent identifier attached to their browsing.

The automatic cookie clearing is where it becomes practical for daily use. Instead of remembering to open a private window every time you check something sensitive, you browse normally, whitelist the handful of sites where you want to stay signed in, and let the rest wipe themselves on exit. The result is a browser you can leave open all day without accumulating a trail you did not ask for.

## Getting Started

1. Download the O And O Browserprivacy 19 installer for Windows and run it, accepting the default install path unless you need a different drive.
2. Launch the browser from the Start menu; on first run it offers to import bookmarks, history and passwords from an existing browser, which you can accept or skip.
3. Open Settings > Privacy and confirm that tracker blocking and fingerprint randomization are both set to Standard or Strict, depending on how much site breakage you are willing to tolerate.
4. Open Settings > Search and select your preferred private search provider so the address bar uses it by default.
5. Visit a few sites you use regularly, then open Settings > Cookies and add the ones you want to stay signed in to the whitelist before enabling clear-on-exit.
6. Close the browser completely and reopen it, then check that your whitelisted sites are still logged in and the rest have been cleared.

## Common Tasks

**Stay signed in to a handful of sites.** Open Settings > Cookies and add the domains you want to keep to the whitelist, then enable clear-on-exit. Everything not on the list is wiped when you close the browser.

**Check what a page is loading.** Click the shield icon in the address bar to see how many trackers were blocked on the current page and toggle blocking off for that site if something breaks. The setting applies only to that domain.

**Import your existing bookmarks.** Go to Menu > Bookmarks > Import and choose Chrome, Edge or Firefox. The browser reads the local profile of the selected browser and copies bookmarks, history and saved passwords into O And O Browserprivacy 19.

**Set it as your default browser.** Open Windows Settings > Apps > Default apps, search for O And O Browserprivacy 19 and set it as the handler for HTTP, HTTPS and .html files. The browser will then open links from other applications.

## FAQ

### Does O And O Browserprivacy 19 work with Chrome extensions?

It is built on Chromium, so most extensions from the Chrome Web Store can be installed, though a few that rely on deep browser integration may not behave identically. Privacy-focused extensions are generally unnecessary because the browser already handles blocking and fingerprinting.

### What happens to my saved passwords if I enable clear-on-exit?

Saved passwords are stored separately from cookies and site storage, so clearing on exit does not remove them. The clear-on-exit option affects cookies, cache and local site data only, not the password manager.

### Can I turn off fingerprint randomization for a specific site?

Yes. Open the shield panel for that site, expand the fingerprinting section and choose the exception option. The change applies to that domain only and the browser remembers it across sessions.

### Where does the browser store my profile and history?

The profile lives under your Windows user folder in AppData, in a folder named after the application. Backing up that folder preserves bookmarks, settings and history, and deleting it resets the browser to a fresh install state.

## Notes

O And O Browserprivacy 19 is a product of O And O. Windows is a trademark of Microsoft Corporation. Chromium is an open-source project maintained by Google and contributors. Other product names mentioned are the property of their respective owners.