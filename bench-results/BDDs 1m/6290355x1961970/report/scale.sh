#!/bin/bash

sed \
  -e 's/height="500"/height="528"/' \
  -e 's/viewBox="0 0 656.84 500"/viewBox="0 0 656.84 528"/' \
  -e 's/font-size="12.00"/font-size="18.00"/g' \
  -e 's/stroke-width="2.00"/stroke-width="3.00"/g' \
  -e 's/stroke-width="1.00"/stroke-width="1.50"/g' \
  -e 's/stroke-width="0.50"/stroke-width="0.75"/g' \
  -e 's/translate(63.72,/translate(61.86,/g' \
  -e 's/,464.30)/,469.15)/g' \
  -e 's/translate(563.93,75.91)/translate(342.70,516.70)/' \
  -e 's/572.32,76.51 614.88,76.51 614.88,67.51 572.32,67.51/351.09,517.50 393.65,517.50 393.65,504.00 351.09,504.00/' \
  violin-edited.xml > violin-scaled.svg

