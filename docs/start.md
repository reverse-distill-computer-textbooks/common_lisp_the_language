# Start here

This independent guide follows the [1984 first edition of Guy L. Steele Jr.’s *Common Lisp: The Language*](https://www.bitsavers.org/pdf/dec/_Books/_Digital_Press/Steele_Common_Lisp_Reference_Manual_1984.pdf#page=6), Digital Press, ISBN 0-932376-41-X. It covers the 25 chapters in print order. CLtL2 and ANSI Common Lisp are later documents. Some type, character, package, I/O, and error details do not carry over unchanged.

![A vector with room for five elements and only three active elements](../images/fill-pointer.svg)

## How to study

Use the [chapter index](../CHAPTERS.md) or search for a term. For each operation, ask what it takes as input, what it returns (including any additional values), and whether it mutates or aliases existing objects. Resolve disagreements about modern behavior against the applicable language specification, not against a familiar spelling.

## Fill-pointer lab

A fill pointer is an active-length boundary. The example uses a preallocated vector with five physical slots but only three logical elements. Observe how a push increments the boundary and a pop decrements it. Physical capacity and logical sequence length are separate. This model is not a full array implementation.

- [Python source](../examples/python/vector.py)
- [Rust source](../examples/rust/vector.rs)

## Reader lab

The bounded teaching reader handles a small grammar of S-expressions. Read syntax into data, not executable source: neither port evaluates a form or implements arbitrary Common Lisp reader macros. Try a nested list, then remove a closing delimiter and check that the failure is explicit.

- [Python source](../examples/python/reader.py)
- [Rust source](../examples/rust/reader.rs)
