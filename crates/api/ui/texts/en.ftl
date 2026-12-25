# The English texts of the page (musicindex ADR 0162).

## Sizes. The unit has 1,024 of the unit before it.

size-b = { $value } B
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
# The full size of an audio file, in the rows of "Properties".
size-in-bytes =
    { $count ->
        [one] { $count } byte
       *[other] { $count } bytes
    }

## Numbers

# A share of a payment. The space before the sign does not break.
percent = { $value }{ "\u00A0" }%
