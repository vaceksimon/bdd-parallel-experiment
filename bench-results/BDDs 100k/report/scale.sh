#!/bin/bash

sed \
  -e 's/viewBox="0 0 1280 720"/viewBox="-55 -25 1280 800"/' \
  -e 's/font-size="12.00"/font-size="36.00"/g' \
  -e 's/stroke-width="2.00"/stroke-width="4.00"/g' \
  -e 's/stroke-width="1.00"/stroke-width="2.00"/g' \
  -e 's/scale(3.38)/scale(6.00)/g' \
  -e 's/translate(64.14,/translate(62.00,/g' \
  -e 's/684.30)/700.00)/g' \
  -e 's/translate(19.18,358.21)/translate(-16.00,358.21)/' \
  -e 's/translate(579.47,711.30)/translate(579.47,748.00)/' \
  -e 's/translate(579.47,30.91)/translate(579.47,24.00)/' \
  -e 's/translate(1162.53,66.91)/translate(1162.53,82.00)/' \
  -e 's/M1111.58,63.01 L1154.14,63.01/M1111.58,70.00 L1154.14,70.00/' \
  -e 's/translate(1162.53,84.91)/translate(1162.53,136.00)/' \
  -e 's/M1111.58,81.01 L1154.14,81.01/M1111.58,124.00 L1154.14,124.00/' \
  -e 's/translate(1162.53,102.91)/translate(1162.53,190.00)/' \
  -e 's/M1111.58,99.01 L1154.14,99.01/M1111.58,178.00 L1154.14,178.00/' \
  -e 's/translate(1162.53,120.91)/translate(1162.53,244.00)/' \
  -e 's/M1111.58,117.01 L1154.14,117.01/M1111.58,232.00 L1154.14,232.00/' \
  -e 's/translate(1162.53,138.91)/translate(1162.53,298.00)/' \
  -e 's/M1111.58,135.01 L1154.14,135.01/M1111.58,286.00 L1154.14,286.00/' \
  lines-edited.svg > lines-scaled.svg

