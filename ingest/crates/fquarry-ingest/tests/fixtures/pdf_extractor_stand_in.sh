#!/bin/sh
# Stands in for pdftotext in the tests of the table reader, which are about what is done with the words and
# not about reading a PDF. The "document" is a first line and then what the extractor is to print.
read -r first
case $first in
  *complains*) echo "Syntax Warning: invented" >&2 ;;
  *fails*) exit 1 ;;
esac
exec /bin/cat
