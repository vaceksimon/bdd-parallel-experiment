#!/bin/bash

sed \
  -e 's/viewBox="0 0 1280 720"/viewBox="-55 -25 1300 800"/' \
  -e 's/font-size="12.00"/font-size="36.00"/g' \
  -e 's/stroke-width="2.00"/stroke-width="4.00"/g' \
  -e 's/stroke-width="1.00"/stroke-width="2.00"/g' \
  -e 's/scale(3.38)/scale(6.00)/g' \
  -e 's/translate(64.14,/translate(62.00,/g' \
  -e 's/684.30)/700.00)/g' \
  -e 's/translate(19.18,358.21)/translate(-16.00,358.21)/' \
  -e 's/translate(587.86,711.30)/translate(587.86,748.00)/' \
  -e 's/translate(587.86,30.91)/translate(587.86,24.00)/' \
  -e 's/translate(1179.31,66.91)/translate(1179.31,82.00)/' \
  -e 's/M1128.36,63.01 L1170.92,63.01/M1128.36,70.00 L1170.92,70.00/' \
  -e 's/translate(1179.31,84.91)/translate(1179.31,136.00)/' \
  -e 's/M1128.36,81.01 L1170.92,81.01/M1128.36,124.00 L1170.92,124.00/' \
  -e 's/translate(1179.31,102.91)/translate(1179.31,190.00)/' \
  -e 's/M1128.36,99.01 L1170.92,99.01/M1128.36,178.00 L1170.92,178.00/' \
  -e 's/translate(1179.31,120.91)/translate(1179.31,244.00)/' \
  -e 's/M1128.36,117.01 L1170.92,117.01/M1128.36,232.00 L1170.92,232.00/' \
  -e 's/translate(1179.31,138.91)/translate(1179.31,298.00)/' \
  -e 's/M1128.36,135.01 L1170.92,135.01/M1128.36,286.00 L1170.92,286.00/' \
  lines-edited.svg > lines-scaled.svg

