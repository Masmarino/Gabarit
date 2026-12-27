#!/bin/zsh
set -e
cd "${0:A:h:h}"

URL=http://127.0.0.1:6006

if curl -s -o /dev/null --max-time 1 $URL; then
  echo "Storybook is already running: $URL"
  open $URL
  exit
fi

wanted=$(cat .nvmrc)
if [[ $(node -v 2>/dev/null) != v$wanted.* ]]; then
  [[ -s ~/.nvm/nvm.sh ]] || { echo "Node $wanted is needed: https://nodejs.org"; exit 1 }
  source ~/.nvm/nvm.sh --no-use
  nvm use $wanted
fi

if [[ ! -e node_modules/.package-lock.json || package-lock.json -nt node_modules/.package-lock.json ]]; then
  echo "Installing the packages…"
  npm ci
fi

(until curl -s -o /dev/null --max-time 1 $URL; do sleep 1; done; open $URL) &
opener=$!
trap "kill $opener 2>/dev/null || true" EXIT INT TERM
npm run storybook
