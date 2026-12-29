# Circuits

lexis can read Verilog and SystemVerilog too: `.v`, `.sv`, `.vh` and `.svh`. It's left out of the normal build because the
grammar more than doubles the size of the program. To build it in:

```sh
cargo install --path . --locked --features circuits
```

A module or an interface shows up as a type, and an instance counts as a use of its module. Instances are linked by name. If several
modules share that name, the nearest one is taken, and if none is nearer than the others, none is.

It reads modules and interfaces with their ports, parameters, signals and instances, and also packages, typedefs, functions, tasks,
classes, `include` and `import`.

It doesn't read macros (so nothing that only a macro writes), gates, assertions, constraints, coverage, modports, or interfaces named
as a port type without a modport.

Two more things to know. All branches of `` `ifdef `` count, because no file list or build setting is read. And the wiring itself isn't
drawn, nor is anything a chip's pins reach.
