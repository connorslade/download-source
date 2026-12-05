# download-source

a firefox extension that tags downloaded files (including saved images) with metadata indicating their source web address (user.xdg.origin.url).
only supported on unix systems that support extended attributes.

## example

the [dolphin file browser](https://apps.kde.org/dolphin/) recognizes the origin url tag by default.

![](https://github.com/user-attachments/assets/45f3a991-2a13-4ef1-bb18-c57bbb4adfc3)

## installation

download and extract the `.zip` from the [latest release](https://github.com/connorslade/download-source/releases).

in order to set extended file attributes, a helper library must be installed before the browser extension.
this can be done automatically by running the provided `install.sh` script.
then you can [manually install](https://wiki.mozilla.org/Installing_Extensions) the `extension.xpi` as a firefox extension.

alternatively to install manually, you can move `manifest.json` into a [supported directory](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_manifests#manifest_location) and modify it's `path` property to match that of the downloaded `download_source` binary.
note that the manifest file can have any valid JSON file name.
