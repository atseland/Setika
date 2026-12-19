#!/bin/sh
# Kontrollkoden Setika viser under SEB (KR2): de første 8 tegnene av SHA-256(adressen + Config Key),
# slik SEB regner `SafeExamBrowser.security.configKey` (seb-mac `configKeyForURL`, seb-win
# `CalculateConfigurationKeyHash`). Config Key står i SEB Config Tool for den lagrede fila.
#   sh seb/kontrollkode.sh <config-key-hex> [startadresse]
key=$(printf '%s' "${1:?Config Key (64 heksadesimale tegn)}" | tr 'A-F' 'a-f')
url=${2:-https://cas.lektorseland.no/app/?profil=matematikk}
printf '%s%s' "${url%%#*}" "$key" | shasum -a 256 | cut -c1-8
