#!/bin/bash

sed \
  -e 's/viewBox="0 0 1280 720"/viewBox="-45 -25 1305 800"/' \
  -e 's/font-size="12.00"/font-size="36.00"/g' \
  -e 's/stroke-width="2.00"/stroke-width="4.00"/g' \
  -e 's/stroke-width="1.00"/stroke-width="2.00"/g' \
  -e 's/scale(3.38)/scale(6.00)/g' \
  -e 's/translate(55.75,/translate(50.00,/g' \
  -e 's/684.30)/700.00)/g' \
  -e 's/translate(19.18,358.21)/translate(-8.00,358.21)/' \
  -e 's/translate(592.05,711.30)/translate(592.05,748.00)/' \
  -e 's/translate(592.05,30.91)/translate(592.05,24.00)/' \
  -e 's/translate(1196.09,66.91)/translate(1196.09,82.00)/' \
  -e 's/M1145.14,63.01 L1187.70,63.01/M1145.14,70.00 L1187.70,70.00/' \
  -e 's/translate(1196.09,84.91)/translate(1196.09,136.00)/' \
  -e 's/M1145.14,81.01 L1187.70,81.01/M1145.14,124.00 L1187.70,124.00/' \
  -e 's/translate(1196.09,102.91)/translate(1196.09,190.00)/' \
  -e 's/M1145.14,99.01 L1187.70,99.01/M1145.14,178.00 L1187.70,178.00/' \
  -e 's/translate(1196.09,120.91)/translate(1196.09,244.00)/' \
  -e 's/M1145.14,117.01 L1187.70,117.01/M1145.14,232.00 L1187.70,232.00/' \
  -e 's/translate(1196.09,138.91)/translate(1196.09,298.00)/' \
  -e 's/M1145.14,135.01 L1187.70,135.01/M1145.14,286.00 L1187.70,286.00/' \
  lines-edited.svg > lines-scaled.svg

