#!/bin/bash

sed \
  -e 's/viewBox="0 0 1280 720"/viewBox="-45 -25 1255 800"/' \
  -e 's/font-size="12.00"/font-size="36.00"/g' \
  -e 's/stroke-width="2.00"/stroke-width="4.00"/g' \
  -e 's/stroke-width="1.00"/stroke-width="2.00"/g' \
  -e 's/scale(3.38)/scale(6.00)/g' \
  -e 's/translate(47.36,/translate(42.00,/g' \
  -e 's/684.30)/700.00)/g' \
  -e 's/translate(19.18,358.21)/translate(-8.00,358.21)/' \
  -e 's/translate(562.69,711.30)/translate(562.69,748.00)/' \
  -e 's/translate(562.69,30.91)/translate(562.69,24.00)/' \
  -e 's/translate(1145.75,66.91)/translate(1145.75,82.00)/' \
  -e 's/M1094.80,63.01 L1137.36,63.01/M1094.80,70.00 L1137.36,70.00/' \
  -e 's/translate(1145.75,84.91)/translate(1145.75,136.00)/' \
  -e 's/M1094.80,81.01 L1137.36,81.01/M1094.80,124.00 L1137.36,124.00/' \
  -e 's/translate(1145.75,102.91)/translate(1145.75,190.00)/' \
  -e 's/M1094.80,99.01 L1137.36,99.01/M1094.80,178.00 L1137.36,178.00/' \
  -e 's/translate(1145.75,120.91)/translate(1145.75,244.00)/' \
  -e 's/M1094.80,117.01 L1137.36,117.01/M1094.80,232.00 L1137.36,232.00/' \
  lines-edited.svg > lines-scaled.svg

