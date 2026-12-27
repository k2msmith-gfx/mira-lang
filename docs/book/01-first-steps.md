# 1. First steps

In this chapter you start Mira, type at its prompt, run a program from a
file, and make your first picture: a gradient that grows into a sunset.

![A sunset: a dark sky that turns orange towards the horizon, with half a sun](images/01-sunset.png)

## What Mira is

Mira is a language for graphics work. It looks like C or Rust, with braces
and infix operators, and it is compiled to machine code. But it is used the
way a Lisp or a Smalltalk is used: the program stays running while you
change it.

Three things set it apart from the language you know:

- **Vectors are built in.** `vec3(1, 0.5, 0) * 2` is not a library call. The
  compiler knows vectors, matrices and quaternions as it knows numbers.
- **Types are optional.** Leave them out and the code is dynamic, as in
  Python. Write them where speed matters and the code is as tight as C.
  Chapter 8 measures the difference.
- **The program is live.** Every function can be defined again while the
  program runs, and the next call uses the new one. Chapter 11 is about
  that, but you will meet it in five minutes.

## Getting Mira

Mira is built from its source with Rust and LLVM. The repository has a Nix
flake that brings both:

```
git clone https://github.com/k2msmith-gfx/mira
cd mira
nix develop
cargo build --release
```

The program is then `target/release/mira`. Put it on your `PATH`, or write
the path out where this book says `mira`.

```
$ mira -e '1 + 2'
3
```

`-e` evaluates one expression, prints its value and leaves. It is handy for
a quick sum, and for checking that Mira is there.

## The prompt

`mira` with nothing after it opens a prompt.

```
$ mira
mira 0.1.0  (,help for commands)
main> 1 + 2
3
main> let r = 2.0
main> PI * r * r
12.566370614359172
main> fn area(r) { PI * r * r }
area
main> area(3)
28.274333882308138
main> "area: {area(3):.2}"
"area: 28.27"
main> vec3(1, 0.5, 0) * 2
vec3(2.0, 1.0, 0.0)
```

Each line is compiled and run as you enter it. A few things to notice:

- `let` gives a value a name. It prints nothing.
- `fn` defines a function, and prints its name to say so.
- There are no semicolons. A statement ends where its line ends.
- A function's value is the value of its last expression. There is a
  `return`, but you seldom need it.
- Inside a string, `{...}` holds code whose value is put into the text.
  After a colon comes a format: `.2` is two digits after the point.
- A value is printed the way you would type it. A str comes back in quotes,
  a vector as `vec3(...)`.

`main>` is the name of the module you are typing in. Chapter 10 has more
than one.

Now define `area` again, with a mistake in it, and call it:

```
main> fn area(r) { 3 * r * r }
area
main> area(3)
27
```

Nothing was restarted. The name `area` now points at new code, and every
caller, from this moment, gets that code. That is true at the prompt and it
is true inside a program that has been running for an hour.

![What you type is compiled a form at a time; each name in the image points at its machine code](figures/01-live-image.svg)

The running program is called the **image**. A *form* is one whole thing
at the top level: a `fn`, a `let`, a `struct`, an expression. Mira compiles
each form by itself, which takes a few milliseconds, so there is no
"build" to wait for.

### When something is wrong

Type a name that does not exist:

```
main> x
error: `x` is not defined
  at <repl>:1:1
  1 | x
    | ^
  hint: define it before this line runs, with `let x = ...` or `fn x() { ... }`
```

Every error in Mira has these parts: what is wrong, where, the line with a
mark under the place, and usually a hint that says what to try. Read the
hint. Chapter 9 is about errors, and about the break prompt that lets you
look around inside a program that has stopped.

### Asking the prompt

A line that starts with a comma is a command to the prompt, not Mira code.

```
main> ,doc mix
fn mix(a, b, t)

Between a and b: a when t is 0, b when t is 1.
main> ,help
  ,load FILE   evaluate a file
  ,time EXPR   evaluate, and print how long it ran
  ,doc NAME    how a function or struct is defined, and what its `///` lines say
  ,sig NAME    how a function or struct is defined
  ,apropos T   the names that contain T, each with its definition
  ,help        this list
  ,quit        leave (so does Ctrl-D)
```

`,apropos` is the one to remember when you wonder whether Mira has a
function for something: `,apropos sqrt`, `,apropos file`.

## A program in a file

A program is a file whose name ends in `.mira`, with a function `main`.

```
// The smallest program: `mira hello.mira` loads the file and calls main().

fn main() {
    print("Hello, Mira")
}
```

```
$ mira examples/book/01-first-steps/hello.mira
Hello, Mira
```

`mira FILE` compiles every form in the file, in order, and then calls
`main()`. Comments start with `//` and run to the end of the line.

Every program in this book is in `examples/book`, in a directory named
after its chapter. Run them, then change them: that is what they are for.

## A first picture

`image(width, height)` makes a picture in memory. `img[x, y] = colour` sets
one pixel, where a colour is a `vec3` of red, green and blue, each from 0
to 1. `img.save` writes a PNG file.

```
fn main() {
    let img = image(480, 240)
    for y in 0..img.height {
        for x in 0..img.width {
            let u = x / float(img.width)    // 0 at the left edge, 1 at the right
            let v = y / float(img.height)   // 0 at the top, 1 at the bottom
            img[x, y] = vec3(u, v, 0.5)
        }
    }
    img.save("gradient.png")
    print("wrote gradient.png, {img.width} by {img.height}")
}
```

```
$ mira examples/book/01-first-steps/gradient.mira
wrote gradient.png, 480 by 240
```

![A gradient: red grows to the right, green grows downwards](images/01-gradient.png)

- `0..img.width` is a range: 0, 1, 2, up to but not including the width.
- Pixel (0, 0) is the top left corner, and `y` grows downwards.
- Red is `u`, so it grows to the right. Green is `v`, so it grows downwards.

> **Coming from Python:** `x / img.width` would be 0 for every pixel. `x`
> and the width are both ints, and an int divided by an int is an int, as
> in C: `7 / 2` is `3`. `float(...)` makes one side a float, and then the
> division keeps its fraction. Forget it, and your picture is one flat
> colour. Chapter 2 has the rules.

## From gradient to sunset

The gradient computes its colour in the middle of two loops. The next
version, `sunset.mira`, moves that work into small functions. The loops
stay the same from now on; the picture is all in `colour`.

```
let night  = vec3(0.10, 0.10, 0.30)
let orange = vec3(1.00, 0.55, 0.20)
let yellow = vec3(1.00, 0.95, 0.70)

/// The sky's colour at height v: 0 is the top of the picture, 1 the horizon.
fn sky(v) {
    mix(night, orange, v * v)
}

/// How much of the sun covers the point (u, v): 1 inside it, 0 outside,
/// and in between for the width of a soft edge.
fn sun(u, v) {
    let d = length(vec2(u, v) - vec2(0.5, 0.8))
    1.0 - smoothstep(0.10, 0.11, d)
}

fn colour(u, v) {
    if v > 0.8 {
        vec3(0.05, 0.05, 0.12)                  // the sea, below the horizon
    } else {
        mix(sky(v / 0.8), yellow, sun(u, v))
    }
}
```

There is a good deal of Mira in these twenty lines.

- **`let` at the top level** names a value for the whole file.
- **`mix(a, b, t)`** is `a` when `t` is 0, `b` when `t` is 1, and a blend in
  between. It works on numbers and on vectors. `v * v` keeps the sky dark
  for longer and brings the orange in late.
- **`length`** of the difference of two points is the distance between
  them. `sun` measures how far the pixel is from the sun's centre.
- **`smoothstep(lo, hi, x)`** is 0 below `lo`, 1 above `hi`, and a smooth
  ramp between them. It gives the sun a soft edge one hundredth of the
  picture high instead of a jagged one.
- **`if` is an expression.** It has a value, the value of the branch that
  ran, and here that value is what `colour` gives back. There is no
  `return` anywhere.
- **`///` lines document** the function that follows. `,doc sun` at the
  prompt shows them.

These names, `mix`, `length`, `smoothstep`, come from GLSL, the language
of shaders. If you have written a shader, you know most of Mira's maths
already.

`main` is the two loops again:

```
fn main() {
    let img = image(480, 240)
    let h = float(img.height)
    for y in 0..img.height {
        for x in 0..img.width {
            // u is measured in picture heights, so the sun stays round
            let u = (x - img.width / 2) / h + 0.5
            img[x, y] = colour(u, y / h)
        }
    }
    img.save("sunset.png")
}
```

### Work on it live

Here is the way to work on a picture like this. Start the prompt in the
example's directory and load the file:

```
$ cd examples/book/01-first-steps
$ mira
mira 0.1.0  (,help for commands)
main> ,load sunset.mira
sky
sun
colour
main
main> sky(0.0)
vec3(0.1, 0.1, 0.3)
main> sky(1.0)
vec3(1.0, 0.55, 0.2)
main> sun(0.5, 0.8)
1.0
main> sun(0.5, 0.5)
0.0
```

`,load` prints the name of each function as it defines it. You can call any function in the file with values of your own, which is
the quickest way to find out why a picture is wrong. Now change the sky by
typing a new `sky`, and draw again:

```
main> fn sky(v) { mix(night, vec3(0.9, 0.3, 0.5), v) }
sky
main> main()
```

Open `sunset.png`: the sky is pink. Only `sky` was compiled again. When
you like what you have, put it in the file. In chapter 11 you do the same
from rayed, the editor, where sending a function to the running program is
one keystroke.

## A picture in a window

Saving a file and opening it is a slow way to look at a picture. The
package `screen`, which comes with Mira, puts an image in a window.
`sunset2.mira` is the sunset with a sun that goes down:

```
import screen
```

```
/// Where the sun is after some seconds: it sets in ten, and starts again.
fn height(seconds) {
    0.3 + 0.07 * (seconds % 10)
}

fn paint(img, at) {
    let h = float(img.height)
    for y in 0..img.height {
        for x in 0..img.width {
            let u = (x - img.width / 2) / h + 0.5
            img[x, y] = colour(u, y / h, at)
        }
    }
}

fn main() {
    let img = image(480, 240)
    while screen.show(img, title: "Sunset") {
        paint(img, height(screen.time()))
    }
}
```

```
$ mira examples/book/01-first-steps/sunset2.mira
```

`sun` and `colour` now take the sun's height, `at`, and the two loops have
moved into `paint`. The rest is three names from `screen`:

- **`import screen`** makes the package's functions available, each
  written with `screen.` before it. Chapter 10 is about `import`.
- **`screen.show(img)`** opens the window the first time it is called, and
  from then on copies the image to it. It is `true` while the window is
  open and `false` once you have closed it, with Esc or its close button.
  So `while screen.show(img) { ... }` is a loop that ends when you have
  seen enough.
- **`screen.time()`** is the seconds since the window opened.

The sun moves about twenty times a second, which is as fast as this
program paints 115,200 pixels. Chapter 8 makes such a loop fifty times
faster.

A program that makes one picture, and has no loop to keep it going, shows
it and then waits:

```
screen.show(img)
screen.wait()       // until the window is closed
```

A program that takes minutes over a picture can call `screen.show(img)`
after every row and be watched while it works.

### The window and the prompt

At the prompt the window stays open while you type, so the picture and
the code that makes it are side by side:

```
main> ,load sunset2.mira
sky
sun
colour
height
paint
main
main> let img = image(480, 240)
main> paint(img, 0.5)
main> screen.show(img)
true
main> fn sky(v) { mix(night, vec3(0.9, 0.3, 0.5), v) }
sky
main> paint(img, 0.5)
main> screen.show(img)
true
```

After the first `show` the window has the orange sky. After the second it
has the pink one, in the same window.

`screen` also knows the keys and the mouse: `screen.key(screen.KEY_SPACE)`
is whether a key is held down, `screen.pressed(screen.KEY_SPACE)` whether
it went down just now, and `screen.mouse()` is the pixel of the image
under the mouse, as a `vec2`. `,doc screen.mouse` at the prompt says more,
and `lib/screen/screen.mira` is short enough to read.

## A picture from a file

`load_image(path)` is the other direction from `save`: it reads a PNG or a
JPEG file and gives an image. `night.mira` loads `evening.jpg`, which lies
beside it, and changes every pixel:

```
/// A colour as it looks by moonlight.
fn moonlit(c) {
    let grey = (c.r + c.g + c.b) / 3
    mix(vec3(grey), c, 0.3) * vec3(0.35, 0.45, 0.8)
}

fn main() {
    let img = load_image("evening.jpg")
    for y in 0..img.height {
        for x in 0..img.width {
            img[x, y] = moonlit(img[x, y].rgb)
        }
    }
    img.save("night.png")
    print("wrote night.png, {img.width} by {img.height}")
}
```

```
$ cd examples/book/01-first-steps
$ mira night.mira
wrote night.png, 480 by 240
```

![The sunset by night: a dark blue sky and a pale blue sun](images/01-night.png)

- `img[x, y]` reads a pixel as it sets one. What it gives is a `vec4`: red,
  green, blue and alpha, which is how solid the pixel is. `.rgb` takes the
  first three as a `vec3`, and `c.r` is one of them. Chapter 5 has more
  on these names.
- `vec3(grey)` is a vector whose three parts are all `grey`, and one
  vector times another multiplies part by part.
- The file's name is looked for in the directory `mira` was started in,
  hence the `cd`. A file that is not there is an error that says so.

`load_image` also reads Radiance `.hdr` files, whose colours are amounts
of light and may be far above 1.

## Try it

1. Make the gradient go from black at the top to white at the bottom.
2. Move the sun up and to the left, and make it smaller.
3. Give the sea a reflection: below the horizon, use the sky's colour from
   the same distance above it, made darker. (`v` above the horizon that
   mirrors `v` below it is `1.6 - v`.)
4. Add a second, smaller sun, or a moon. `max(a, b)` of two coverages is
   the coverage of both.
5. At the prompt, try `,apropos step` and `,doc smoothstep`.
6. In `sunset2.mira`, make the sky darker as the sun goes down: `sky`
   needs the sun's height too.
7. Show `night.png` in a window instead of saving it, at twice its size:
   `screen.show(img, scale: 2)`.

Next: [Values and control flow](02-values.md).
