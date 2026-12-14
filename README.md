# Common Lisp: The Language (1984)

Original section-by-section study notes for Guy L. Steele Jr., *Common Lisp: The Language*, first edition, Digital Press, 1984, ISBN 0-932376-41-X. The [first-edition scan](https://www.bitsavers.org/pdf/dec/_Books/_Digital_Press/Steele_Common_Lisp_Reference_Manual_1984.pdf#page=6) establishes the outline. See the [chapter index](CHAPTERS.md). These notes do not describe the 1990 second edition or replace the ANSI standard.

## Read locally

```sh
python3 -m http.server 8000
```

Open http://localhost:8000 for the searchable reader. The renderer and syntax highlighter load from CDNs; raw Markdown is also available. This private repository does not have a public Pages URL.

## Run and test the examples

```sh
for lab in reader vector; do
  python3 examples/python/$lab.py
  python3 examples/python/$lab.py --test
  rustc --edition 2021 examples/rust/$lab.rs -o /tmp/cltl-$lab
  /tmp/cltl-$lab
  rustc --edition 2021 --test examples/rust/$lab.rs -o /tmp/cltl-$lab-test
  /tmp/cltl-$lab-test
done
```

The [license](LICENSE) applies to the original notes, diagrams, and code here, not to the textbook.
