---
question: "How do compilers turn an SSA control-flow graph with arbitrary branches and loops (br, condbr, block parameters) into WebAssembly's structured control flow (Relooper, Stackifier, the 'Beyond Relooper' algorithm), and which Rust crates (such as wasm-encoder) help emit the module?"
asked_by: the intake review (D-65 and D-12: a wasm32 emitter is needed if Cranelift is chosen)
researched: 2026-12-23
kind: research
---
# Lowering an SSA CFG to WebAssembly structured control flow: Relooper, Stackifier, Beyond Relooper, and Rust emit crates

WebAssembly has only well-nested block/loop/if and branches (br, br_if, br_table) that target an enclosing construct by relative depth, so an arbitrary CFG must be restructured. Emscripten's Relooper is a greedy pattern matcher that falls back to a 'label' variable. Stackifier (LLVM's wasm backend, Cheerp) orders blocks topologically, wraps loops in loop...end and forward-branch targets in block...end; it handles reducible CFGs with no extra variable, and irreducible ones need loop headers merged through a dispatcher or block duplication. Ramsey's 'Beyond Relooper' (ICFP 2022, used in GHC's wasm backend) does the same for reducible CFGs as a recursive function over the dominator tree. For emitting the module, wasm-encoder (Module, sections, Function, Instruction with Block/Loop/If/Br/BrIf/BrTable) is the low-level writer, wasmparser validates the result, and walrus is a higher-level builder. I found no Rust crate that implements Relooper, Stackifier or Beyond Relooper; that is a gap. Block parameters (phis) have no wasm-level counterpart in my sources; they need a mapping to locals or block results, which I could not source. The ACM paper and the Emscripten paper PDF could not be read (HTTP 403 or binary PDF), so details of Beyond Relooper rest on the author's page and one blog.

## Facts

- WebAssembly structured control instructions (block, loop, if, try_table) must be well-nested. (version WebAssembly 3.0, 2026-12-11)
  > As the grammar prescribes, they must be well-nested.
  Source: https://webassembly.github.io/spec/core/syntax/instructions.html#control-instructions

- Branch labels are not a flat namespace: they are only visible inside their construct, so a branch can only reference an enclosing construct. (version WebAssembly 3.0, 2026-12-11)
  > Consequently, labels can only be referenced from within the associated structured control instruction.
  Source: https://webassembly.github.io/spec/core/syntax/instructions.html#control-instructions

- A taken branch unwinds the operand stack to the height at entry of the targeted construct, so values live across a branch must be in locals or passed as branch operands. (version WebAssembly 3.0, 2026-12-11)
  > Taking a branch unwinds the operand stack up to the height where the targeted structured control instruction was entered.
  Source: https://webassembly.github.io/spec/core/syntax/instructions.html#control-instructions

- Forward branches (to block/if) carry the block's result values; backward branches (to loop) carry the loop's input (parameter) values. This is the wasm-level mechanism closest to SSA block parameters. (version WebAssembly 3.0, 2026-12-11)
  > Backward branches require operands according to the input of the targeted block’s type, i.e., represent the values consumed by the restarted block.
  Source: https://webassembly.github.io/spec/core/syntax/instructions.html#control-instructions

- In WebAssembly, br takes a mandatory relative depth; a br to a loop acts like continue and a br to a block acts like break. (version WebAssembly MVP (article), 2019-04-11)
  > Depending on the enclosing scope it is referring to, br has either the semantic of break or the one of continue.
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Any CFG can be turned into structured control flow with a loop plus a helper 'label' variable (a state machine), but at a runtime cost; this is the universal fallback. (version n/a (algorithm description), 2019-04-11)
  > Writing, reading and branching on the label adds overhead to the program execution.
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Emscripten's Relooper is a greedy pattern-matching algorithm that falls back to the label variable when no pattern matches. (version Relooper as of Cheerp < 2.0, 2019-04-11)
  > In short, it is a greedy algorithm that tries to find some common patterns in the CFG, and falls back to our naive approach with the label variable when it can’t match any pattern.
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- A reducible CFG can be converted to loops, conditionals and multilevel break/continue (the constructs wasm has) without a label variable. (version n/a (algorithm description), 2019-04-11)
  > as long as the CFG is reducible , we can convert it to a structured form consisting of loops, conditional branches , and multilevel continue and break statements
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- A reducible CFG has forward edges forming a DAG and every back edge's target dominates its source; in effect all loops are single-entry. (version n/a (algorithm description), 2019-04-11)
  > For all back edges (A, B), node B dominates node A.
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Stackifier step 1: topologically sort blocks over forward edges, keeping loop bodies contiguous and dominated by the loop header; wrap each loop in loop...end, so back edges become br to the loop. (version Stackifier (Cheerp variant), 2019-04-11)
  > We enclose each loop in a loop scope (a while(1){/*...*/} in JavaScript and a loop...end in WebAssembly). All the back edges become continue statements (possibly labeled in case of nested scopes).
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Stackifier step 2: a forward edge between non-adjacent blocks needs a block...end whose end is just before the destination; the block is placed just outside the outermost scope that closes between the branch and the destination. (version Stackifier (Cheerp variant), 2019-04-11)
  > Otherwise, we need to place a block scope (a do{/*...*/}while(0) in JavaScript, and a block...end in WebAssembly), such that the destination block is just after the end of the scope.
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Scopes must nest and never intertwine; the dominance ordering constraint on loops is what guarantees this. (version Stackifier (Cheerp variant), 2019-04-11)
  > We cannot intertwine two of them, only nest them:
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- The basic Stackifier produces many block scopes; nesting a block inside the if/else of its only forward predecessor (when it has one) removes them and shrinks code. (version Stackifier (Cheerp variant), 2019-04-11)
  > Then, in the rendering phase, if a block has only one forward predecessor, we nest it directly inside the corresponding branching statement of the predecessor.
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Irreducible CFGs (multiple-entry loops) are found as strongly connected components with more than one entry node (header), and must first be made reducible. (version Stackifier (Cheerp variant), 2019-04-11)
  > SCCs with more than one element are loops We identify all the loop headers, which are the nodes reachable from outside of the SCC If there is more than one, we have a multiple-entry loop
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Two fixes for irreducible loops: block duplication (no runtime cost, possible exponential code growth) or a dispatcher block with a label variable (linear code growth, small runtime cost). (version Stackifier (Cheerp variant), 2019-04-11)
  > The dispatcher block solution has the advantage of increasing the code size only linearly in the worst case, but at the cost of a small runtime penalty.
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Stackifier originated in the upstream LLVM WebAssembly backend; the Cheerp article says that implementation is poorly documented. (version LLVM (as of 2019), 2019-04-11)
  > The Stackifier algorithm has been first implemented in the WebAssembly backend of upstream LLVM .
  Source: https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2

- Beyond Relooper (Ramsey, ICFP 2022) revives a 1973 translation that handles any reducible CFG with no superfluous code, variables or tests. (version Proc. ACM Program. Lang. 6(ICFP), Aug 2022, 2026-12-23)
  > This functional pearl revives a 1973 program translation that can convert any reducible control-flow graph to structured control flow, without introducing superfluous code, variables, or tests.
  Source: https://www.cs.tufts.edu/~nr/

- The key idea of Beyond Relooper is a translation function recursive over the dominator tree. (version Proc. ACM Program. Lang. 6(ICFP), Aug 2022, 2026-12-23)
  > The key new idea is that the translation can be implemented by a function that is recursive over the dominator tree.
  Source: https://www.cs.tufts.edu/~nr/

- The Beyond Relooper algorithm is used in production in GHC's WebAssembly backend (incorporated by Cheng Shao). (version GHC wasm backend, 2026-12-23)
  > which Cheng Shao incorporated into GHC’s WebAssembly back end
  Source: https://www.cs.tufts.edu/~nr/

- Beyond Relooper covers reducible CFGs only; irreducible input needs a separate pre-pass (e.g. node splitting or a dispatcher as in Stackifier). The author's summary states the reducible restriction; the pre-pass is not described on that page. (version Proc. ACM Program. Lang. 6(ICFP), Aug 2022, 2026-12-23)
  > can convert any reducible control-flow graph to structured control flow
  Source: https://www.cs.tufts.edu/~nr/

- wasm-encoder is the main Rust crate for writing a wasm binary: build sections with section-specific builders and add them to a Module. (version wasm-encoder 0.264.0, 2026-12-23)
  > The main builder is the Module . You can build a section with a section-specific builder, like TypeSection or ImportSection , and then add it to the module with Module::section .
  Source: https://docs.rs/wasm-encoder/latest/wasm_encoder/

- Module::finish returns the encoded bytes as a Vec; Module::as_slice borrows them. (version wasm-encoder 0.264.0, 2026-12-23)
  > When you are finished building the module, call either Module::as_slice or Module::finish to get the encoded bytes.
  Source: https://docs.rs/wasm-encoder/latest/wasm_encoder/

- Function bodies are emitted with Function::new(locals) and the instructions() sink, each instruction chained then closed with .end(); the function is added to a CodeSection. (version wasm-encoder 0.264.0, 2026-12-23)
  > let mut f = Function::new(locals); f.instructions() .local_get( 0 ) .local_get( 1 ) .i32_add() .end();
  Source: https://docs.rs/wasm-encoder/latest/wasm_encoder/

- wasm-encoder's Instruction enum has the control-flow instructions a structurizer needs: Block, Loop, If, Else, End, Br (u32 relative depth), BrIf, BrTable (targets, default), Return, Unreachable. BlockType gives the block's type. (version wasm-encoder 0.264.0, 2026-12-23)
  > Unreachable, Nop, Block( BlockType ), Loop( BlockType ), If( BlockType ), Else, End, Br( u32 ), BrIf( u32 ), BrTable( Cow <'a, [ u32 ]>, u32 ),
  Source: https://docs.rs/wasm-encoder/latest/wasm_encoder/enum.Instruction.html

- wasm-encoder's Instruction enum is #[non_exhaustive], so matches on it need a wildcard arm. (version wasm-encoder 0.264.0, 2026-12-23)
  > Non-exhaustive enums could have additional variants added in future. Therefore, when matching against variants of non-exhaustive enums, an extra wildcard arm must be added to account for any future variants.
  Source: https://docs.rs/wasm-encoder/latest/wasm_encoder/enum.Instruction.html

- The wasm-encoder docs example validates the produced bytes with wasmparser::validate. (version wasm-encoder 0.264.0, 2026-12-23)
  > assert! (wasmparser::validate( & wasm_bytes).is_ok());
  Source: https://docs.rs/wasm-encoder/latest/wasm_encoder/

- wasmparser provides a validate function that checks a binary module, usable as a post-emit check of the generated control flow. (version wasmparser 0.264.0, 2026-12-23)
  > Test whether the given buffer contains a valid WebAssembly module or component, analogous to WebAssembly.validate in the JS API.
  Source: https://docs.rs/wasmparser/latest/wasmparser/

- walrus is a higher-level alternative: it builds functions through an InstrSeqBuilder that creates instructions within a block/loop/if-else. (version walrus 0.29.1, 2026-12-23)
  > A builder returned by instruction sequence-construction methods to build up instructions within a block/loop/if-else over time.
  Source: https://docs.rs/walrus/latest/walrus/

- cranelift-frontend builds Cranelift IR (a block-parameter SSA form), not wasm; its FunctionBuilder offers use_var/def_var to translate mutable variables into SSA. It is a reference for the SSA side, not a wasm emitter. (version cranelift-frontend 0.139.1, 2026-12-23)
  > This API has been designed to help you translate your mutable variables into SSA form.
  Source: https://docs.rs/cranelift-frontend/latest/cranelift_frontend/

## Terms

- **Relooper**: Emscripten's greedy algorithm that turns a CFG into structured control flow, falling back to a 'label' variable. (https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2)
- **Stackifier**: Algorithm (LLVM wasm backend, Cheerp) that orders blocks topologically and wraps loops in loop and forward-branch targets in block. (https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2)
- **Beyond Relooper**: Ramsey's 2022 recursive translation over the dominator tree from a reducible CFG to structured control flow. (https://www.cs.tufts.edu/~nr/)
- **reducible CFG**: A CFG whose edges split into forward edges (a DAG) and back edges whose target dominates the source; all loops are single-entry. (https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2)
- **irreducible CFG**: A CFG with a loop that has more than one entry (header); it must be rewritten (dispatcher block or block duplication) before structuring. (https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2)
- **dispatcher block**: A new single loop header that switches on a label variable to the original headers of an irreducible loop. (https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2)
- **label variable**: Helper variable that encodes control-flow state in the universal loop-and-switch fallback; used by Relooper and for irreducible loops. (https://medium.com/leaningtech/solving-the-structured-control-flow-problem-once-and-for-all-5123117b1ee2)
- **structured control flow**: Control flow made of well-nested scoped constructs (block, loop, if) with branches to enclosing labels; the only form wasm allows. (https://webassembly.github.io/spec/core/syntax/instructions.html#control-instructions)
- **wasm-encoder**: Rust crate that encodes WebAssembly modules and components section by section. (https://docs.rs/wasm-encoder/latest/wasm_encoder/)
- **wasmparser**: Rust crate with an event-driven wasm parser and a validator. (https://docs.rs/wasmparser/latest/wasmparser/)
- **walrus**: Rust library for building and transforming wasm modules at a higher level than wasm-encoder. (https://docs.rs/walrus/latest/walrus/)
- **InstrSeqBuilder**: walrus builder for the instructions inside a block, loop or if/else. (https://docs.rs/walrus/latest/walrus/)
