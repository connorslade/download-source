#!/bin/sh

install_target="$HOME/.local/lib/com.connorslade.download-source"

mkdir -p $install_target $HOME/.mozilla/native-messaging-hosts

cp download_source $install_target
cat manifest.json | sed "s|<ABSOLUTE PATH TO EXECUTABLE>|$install_target/download_source|g" > ~/.mozilla/native-messaging-hosts/download_source.json
