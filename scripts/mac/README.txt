lexis @VERSION@ for Macs with Apple silicon

An experimental static analysis and code visualization tool, for people and for agents. It is meant to
help you grok the architectural state of a project from a high level. It changes nothing in your code.

INSTALL
Open Terminal and run (if this folder is in Downloads):

  sh ~/Downloads/lexis-mac-apple-silicon/install.sh

macOS may ask whether Terminal may read your Downloads folder.

This program is not notarised by Apple, so macOS blocks it if you start it as it arrived. install.sh
takes the quarantine mark off the one copy it installs, and leaves Gatekeeper on. Do this only with a
file from the lexis releases or from somebody you trust. install.sh is short; read it first if you like.

FIRST THING TO DO
Go to a project (TypeScript, JavaScript, Rust, Python or Go) and run:

  lexis

A map opens in the browser and follows your changes. Ctrl-C ends it. The page is served to your
computer only. Other things to ask: lexis --help

Parts of lexis read git history. If macOS asks to install developer tools, that is what for.

REMOVE IT
  rm ~/.local/bin/lexis

And, if you added it, the line about .local/bin in ~/.zshrc.
