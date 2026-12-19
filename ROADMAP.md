# oscraft-gcc roadmap

Build an original C and C++ cross-compiler in Rust for the Oscraft SDK. The first deliverable
is a freestanding C compiler that produces x86-64 objects. Pass 1 adds C++
and targets a sysroot without target system headers or libc. The SDK milestone is
a static C program built with Oscraft tools and run under Oscraft in QEMU.

## Compatibility baseline

- **Hosts** — Match oscraft-binutils on x86-64 Linux and Apple Silicon macOS.
- **Target** — Emit little-endian ELF64 through the Oscraft assembler and
  linker. Use the System V AMD64 calling convention and LP64 data model.
  Take process startup, syscalls and library interfaces from Oscraft.
- **Language** — Start with a documented subset of freestanding C17. Track
  missing features and GNU extensions separately. Diagnose unsupported input
  before emitting code.
- **Implementation** — Use public specifications and observable behavior to
  implement each stage in Rust. Use GCC 16.2.0 for development comparisons
  only. Keep GCC sources, GNU tools, libgcc and host libc out of the target
  SDK and the compiler's required build and execution paths.

## Pass 1 configuration

Use [Linux From Scratch, GCC — Pass 1](https://www.linuxfromscratch.org/lfs/view/development/chapter05/gcc-pass1.html)
as the bootstrap model. The following is the GCC 16.2.0 reference invocation
from a separate build directory. Implement its behavior in the Rust driver
and installer. The LFS comparison uses a Linux target and assumes glibc 2.44.
The Oscraft build uses its own target identifier, sysroot and libc ABI.

```sh
../configure                  \
    --target=$LFS_TGT         \
    --prefix=$LFS/tools       \
    --with-glibc-version=2.44 \
    --with-sysroot=$LFS       \
    --with-newlib             \
    --without-headers         \
    --enable-default-pie      \
    --enable-default-ssp      \
    --disable-fixincludes     \
    --disable-nls             \
    --disable-shared          \
    --disable-multilib        \
    --disable-threads         \
    --disable-libatomic       \
    --disable-libgomp         \
    --disable-libquadmath     \
    --disable-libssp          \
    --disable-libvtv          \
    --disable-libstdcxx       \
    --enable-languages=c,c++
```

- **Layout** — Install target-prefixed C and C++ drivers under
  `$LFS/tools/bin`. Resolve target tools from the Pass 1 binutils installation
  and target system paths under `$LFS`. Keep compiler-private headers separate.
- **Bootstrap** — Use the newlib configuration switch to omit libc-dependent
  runtime code. No newlib installation is required. Provide only static
  compiler support for one x86-64 ABI. Skip header rewriting, translated
  diagnostics, threading and every optional library disabled above.
- **Defaults** — Generate position-independent executable code and enable
  strong stack protection by default. Preserve explicit opt-outs. Stack
  protection can emit references to runtime symbols even with libssp disabled.
  Defer ordinary executable linking until startup files and libc are ready.
- **Languages** — Build both front ends. C++ must compile freestanding code
  without installed C++ standard headers or libstdc++.

## 0. Establish the workspace and driver

- [ ] Pin Rust, create a Cargo workspace for the driver and compiler library,
  and run formatting, linting and tests on both hosts.
- [ ] Implement target, prefix and sysroot selection. Test tool discovery
  with an empty target include tree and no host header or library fallback.
- [ ] Define the stage order and argument handling for `-E`, `-S`, `-c`,
  `-o` and linking. Add source locations, failure statuses and diagnostics
  for conflicting options, unavailable stages and missing files.
- [ ] Add an optional fixture generator that records the reference compiler
  version, target, flags and inputs. Compare defined C behavior under matching
  target assumptions. Keep ordinary tests runnable without GCC.

**Exit criterion** — A clean checkout passes CI on both hosts. Driver tests
verify stage selection and failed commands leave no partial outputs.

## 1. Compile one function end to end

- [ ] Tokenize and parse `int exit_status(void) { return 42; }`. Check the
  declaration and return type, then lower the return to a typed intermediate
  representation (IR).
- [ ] Emit `.intel_syntax noprefix`, a global function label, `mov eax, 42`
  and `ret` for `-S`. Invoke the configured Oscraft `as --64` for `-c`.
- [ ] Link the object with oscraft-binutils' `fixtures/source/start.s`
  using Oscraft `ld` for a static link. Compile this fixture with
  `-fno-pie -fno-stack-protector`. Keep this Linux syscall fixture isolated from Oscraft
  startup code.

**Exit criterion** — On both hosts, inspect the ELF machine type and defined
`exit_status` symbol. On x86-64 Linux, the linked executable exits with 42.
A malformed return statement produces a diagnostic at the offending token.

## 2. Preprocess and compile integer programs

- [ ] Implement line splicing, comments, preprocessing tokens, macro expansion,
  conditional inclusion and header lookup with `-I`, `-D` and `-U`. Preserve
  include and macro locations in diagnostics. Implement `-E`.
- [ ] Add scopes, prototypes, local variables, integer conversions, expressions,
  short-circuit evaluation, branches, loops and function calls.
- [ ] Lower control flow to basic blocks. Implement stack slots, register and
  stack arguments, stack alignment and callee-saved registers. Add assembler
  fixtures for each new instruction or addressing mode before relying on it.

**Exit criterion** — Compare preprocessed tokens on shared fixtures. Run
loop and recursion tests and call a seven-argument function in both directions
between C and assembly. Reject incompatible declarations with source locations.

## 3. Support freestanding libraries

- [ ] Add pointers, arrays, strings, typedefs, enums, structures, unions,
  initializers, qualifiers and static storage. Test size, alignment and padding.
- [ ] Emit read-only, initialized and zero-filled data, external references
  and relocations. Test separate compilation and static archive selection.
- [ ] Document compiler-provided headers and required helper symbols. Coordinate
  memory routines and arithmetic helpers with Oscraft libc and the SDK.
  Add `-ffreestanding` and `-mno-red-zone` for low-level code.

**Exit criterion** — Compile a multi-file buffer library, archive it with
Oscraft `ar`, and link a caller. Verify data layout and relocations with
Oscraft `readelf` and check the result against a hand-written assembly caller.

## 3a. Complete Pass 1 before building libc

- [ ] Add C++ parsing, overload resolution, name mangling, classes and
  templates. Test a header-free template instantiation and an `extern "C"`
  function called from C. Track unsupported C++ constructs explicitly.
- [ ] Implement PIE addressing and strong stack protection. Check the default
  link plan for `-pie`, inspect a global address reference and verify guard
  checks on a function whose local array escapes. Repeat with `-fno-pie`,
  `-no-pie` and `-fno-stack-protector` to verify the respective overrides.
- [ ] Install compiler-private headers and static helpers. Test `limits.h`
  both before and after target headers arrive. For the GCC reference, follow
  the LFS post-install step combining `gcc/limitx.h`, `gcc/glimits.h` and
  `gcc/limity.h`. Implement equivalent header delegation in Oscraft.
- [ ] Verify `-dumpmachine`, `-print-sysroot`, `-print-file-name=include`
  and the installed file manifest. Check that no disabled libraries, shared
  runtimes or alternate ABI directories were installed.

**Exit criterion** — With no target libc or system headers, both installed
drivers compile header-free fixtures to ELF64 objects. Check that the C reference
matches the C++ export and audit undefined symbols for unexpected
runtime dependencies. Then stage target API headers and use the installed
C driver to compile the first Oscraft libc objects before enabling hosted links.

## 4. Deliver the Oscraft SDK

- [ ] Extend the Pass 1 sysroot with Oscraft headers and libraries. Support
  `--sysroot`, `-L`, `-l` and `-nostdlib`.
  Prevent implicit searches of host headers, startup objects and libraries.
- [ ] Integrate Oscraft startup objects, libc, linker layout and process exit.
  Build a program that prints a known message and returns a nonzero status.
- [ ] Package host tools and target files with a versioned compatibility
  matrix, reproducible build instructions and source provenance.

**Exit criterion** — For Oscraft M3, each host builds the same test program
from a clean SDK. QEMU with OVMF boots Oscraft, the serial log contains the
message and the guest shell observes the expected status.

## 5. Expand compatibility and optimize

- [ ] Prioritize remaining C17 features from SDK and package builds, including
  variadic calls, floating point, aggregate passing and their ABI tests.
  Track GNU attributes, built-ins and inline assembly by use case.
- [ ] Keep an unoptimized baseline. Add IR verification, constant folding,
  dead code elimination and register allocation incrementally. Measure code
  size and execution time on fixed workloads.
- [ ] Fuzz preprocessing and parsing. Minimize failures into regression cases
  and classify differential failures by language rule and target assumptions.

**Exit criterion** — The published feature matrix links supported features to
tests. Optimized and unoptimized builds agree on the defined-behavior corpus
and pass the guest SDK suite.

## 6. Run the compiler on Oscraft

- [ ] Once the Oscraft Rust toolchain and host services are available, port
  driver process execution, file handling and tool discovery to the guest.
- [ ] Rebuild selected C packages in the guest from pinned inputs and compare
  their outputs with cross-built artifacts. Record any expected differences.

**Exit criterion** — For Oscraft M6, a guest builds, links and runs a C
package using the installed native SDK and verifies its artifact manifest.

## GCC 16.2.0 reference map

Paths below are relative to `/home/chase/mingw/sources/gcc-16.2.0`.
Check `gcc/BASE-VER` when refreshing comparisons. The checkout is optional.

| Design or test question | GCC source references |
| --- | --- |
| How are bootstrap defaults and C++ parsing configured? | `gcc/configure.ac`, `gcc/cp/parser.cc` |
| Which stages and options does the driver select? | `gcc/doc/invoke.texi`, `gcc/gcc.cc`, `gcc/opts.cc` |
| How do includes and macro expansion interact? | `libcpp/files.cc`, `libcpp/lex.cc`, `libcpp/macro.cc`, `gcc/testsuite/gcc.dg/cpp/` |
| Which C constructs and conversions need diagnostics? | `gcc/doc/standards.texi`, `gcc/c/c-parser.cc`, `gcc/c/c-decl.cc`, `gcc/c/c-typeck.cc` |
| Where are control flow and optimization handled? | `gcc/doc/passes.texi`, `gcc/passes.cc`, `gcc/gimple.cc`, `gcc/tree-cfg.cc`, `gcc/tree-ssa.cc` |
| How are operations lowered and registers assigned? | `gcc/cfgexpand.cc`, `gcc/ira.cc`, `gcc/final.cc`, `gcc/config/i386/i386.cc`, `gcc/config/i386/i386.md` |
| Which choices depend on target and runtime configuration? | `gcc/config.gcc`, `libgcc/config.host` (see the `x86_64-*-elf*` cases) |
| Which regression categories need original fixtures? | `gcc/testsuite/gcc.dg/`, `gcc/testsuite/gcc.c-torture/execute/`, `gcc/testsuite/gcc.target/i386/` |
