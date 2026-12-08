# Fonts in server-made PDFs

(ai) The PDFs in `src/domains/verification/pdf.rs` are set in the site's own type, embedded in the binary:

| File | Use | Licence |
|---|---|---|
| `InstrumentSans-Regular.ttf` | Text | SIL Open Font License 1.1 (`OFL-InstrumentSans.txt`) |
| `InstrumentSans-SemiBold.ttf` | Headings, labels | SIL Open Font License 1.1 (`OFL-InstrumentSans.txt`) |
| `InstrumentSerif-Italic.ttf` | Typed signatures | SIL Open Font License 1.1 (`OFL-InstrumentSerif.txt`) |

They are Google Fonts' static instances of Instrument Sans (weights 400 and 600) and Instrument Serif Italic, the
families the site loads. Hashes use DejaVu Sans Mono, and DejaVu (from the `dejavu` crate) stands in for any
character these fonts lack.
