/*
--------------------
Report template, styled after the "Klasyfikator win w Burn" project
(sztuczna_inteligencja-projekt/docs).
--------------------
*/

#import "@preview/codly:1.3.0": *
#import "@preview/codly-languages:0.1.10": *

#let caption-color = rgb(80, 80, 80)

/* Visible marker for missing information; pair every use with a `// TODO:` comment. */
#let todo(body) = highlight(fill: rgb(255, 255, 0, 128))[*TODO:* #body]

/* Plain section number ("2.3") for prose like "podrozdział 2.3". */
#let sref(target) = context {
  let location = query(target).first().location()
  link(location, numbering("1.1", ..counter(heading).at(location)))
}

#let titlepage(title, course, kind, authors, supervisor) = {
  set par(first-line-indent: 0pt, justify: false)

  align(center + horizon, stack(
    spacing: 1.5em,
    text(size: 1.2em, smallcaps[Politechnika Rzeszowska]),
    smallcaps[Wydział Elektrotechniki i Informatyki],
    v(3.5em),
    image("images/logoweii.jpg", width: 11cm),
    v(3.5em),
    text(size: 1.2em, weight: "bold", course),
    text(size: 1.5em, weight: "black", title),
    text(weight: "bold", kind),
  ))

  place(bottom, grid(
    columns: (auto, 1fr),
    align: (left + bottom, right + bottom),
    text(size: 1.1em)[Prowadzący: #supervisor \ Rzeszów, 2026],
    text(size: 1.1em, authors.map(((name, album)) => smallcaps[#name, #album]).join(linebreak())),
  ))
}

#let raport(title: [], course: [], kind: [Projekt], authors: (), supervisor: [], body) = {
  set document(title: title, author: authors.map(((name, _)) => name))
  set page(paper: "a4", margin: 2.5cm, numbering: "1")
  set text(lang: "pl", size: 11pt, font: "Libertinus Serif")
  set par(
    justify: true,
    linebreaks: "optimized",
    leading: 0.8em,
    spacing: 1.3em,
    first-line-indent: (amount: 1em, all: true),
  )
  set heading(numbering: "1.")

  show: codly-init.with()
  codly(languages: codly-languages)

  show raw: set text(font: "JetBrains Mono NL")
  show raw.where(block: false): it => box(it)
  show raw.where(block: true): set text(size: 0.88em)
  show regex(" ([WwIiAaOoUuZz]) "): it => it.text.slice(0, -1) + "\u{00A0}"

  show figure: set block(breakable: true, above: 1.6em, below: 1.6em)
  show figure.where(kind: image): set block(breakable: false)
  show figure.where(kind: raw): set block(breakable: false)
  show figure.caption: set text(fill: caption-color, style: "italic")
  show figure.caption: set par(justify: false)

  titlepage(title, course, kind, authors, supervisor)
  pagebreak()

  outline()
  pagebreak()

  // Set after the outline, so its title keeps the default size.
  show heading: set text(size: 1.35em)
  show heading: set block(above: 1.5em, below: 1em)

  body
}
