//! What a wired local APIC costs an x86 core an instruction.
//!
//! rsemu-cpu-x86's `x86_dispatch` had an `--apic` option that wired a local
//! APIC to every whole core its tables built. The APIC is this crate's, and
//! this crate depends on rsemu-cpu-x86 rather than the other way round, so
//! when that benchmark moved out of rsemu the option could not go with it.
//! This is the option as a benchmark of its own: the same five workloads, each
//! run through a whole core twice, once bare and once with a local APIC
//! attached the way a machine's realizer attaches one (`wire_apic`). That is
//! what `pc64`, `q35` and the multiprocessor boards run with.
//!
//! The guest never touches the APIC. It is a bootstrap processor's out of
//! reset, so it never has an INIT, a Start-Up or an interrupt for its
//! processor, and the whole of what it adds to a run is the processor asking.
//! The `ratio` column is bare over wired: 1.00x means the APIC is free.
//!
//! Rows are the interpreter's `step` door, then `run_budget` in quanta of
//! 10 000 ticks (`machines/pc64.machine`'s quantum) under each engine this
//! build has: `interp`, and with `jit` the IR engine (`jit`) and the host code
//! generator (`jit-host`; it repeats `jit` unless rsemu-cpu-x86's `jit-x86` is
//! on, which this crate does not forward, so name it on the command line as
//! below, on an x86-64 Linux host). The workloads are `x86_dispatch`'s, copied: five 32-bit
//! protected-mode loops inside the lifted subset, on
//! `rsemu_cpu_x86::differential`'s machine, written there rather than fetched
//! (CLAUDE.md, "Testing"). A change to them belongs in both copies.
//!
//! ```text
//! cargo bench --bench x86_apic_dispatch --features dev-pc,cpu-x86-lift,jit
//! cargo bench --bench x86_apic_dispatch --features dev-pc,cpu-x86-lift,jit -- --insns 20000000 --reps 5
//! cargo bench --bench x86_apic_dispatch --features dev-pc,cpu-x86-lift,jit -- --smoke
//! cargo bench --bench x86_apic_dispatch --features dev-pc,cpu-x86-lift,jit,rsemu-cpu-x86/jit-x86
//! ```

use std::sync::Arc;
use std::time::{Duration, Instant};

use rsemu_core::device::Device;
use rsemu_core::wire::LocalController;
use rsemu_cpu_x86::differential::{self, Case, DATA};
use rsemu_cpu_x86::{Engine, X86};
use rsemu_dev_pc::apic::LocalApic;

/// `machines/pc64.machine`'s quantum, in ticks.
const BUDGET: u64 = 10_000;

fn main() {
    let args = Args::parse(std::env::args().skip(1));
    println!(
        "rsemu x86 local-APIC benchmark — {} guest instructions per run, best of {}\n",
        args.insns, args.reps
    );
    println!(
        "{:<20} {:<11} {:>12} {:>12} {:>7}",
        "door", "workload", "bare", "apic", "ratio"
    );
    let doors: [(&str, Option<Engine>); 4] = [
        ("step", None),
        ("run_budget interp", Some(Engine::Interp)),
        ("run_budget jit", Some(Engine::Jit)),
        ("run_budget jit-host", Some(Engine::JitHost)),
    ];
    for (door, engine) in doors {
        for w in workloads() {
            let run = |apic: bool| match engine {
                None => run_step(&w, args.insns, apic),
                Some(engine) => run_budget(&w, args.insns, engine, apic),
            };
            let bare = best(args.reps, || run(false));
            let wired = best(args.reps, || run(true));
            println!(
                "{door:<20} {:<11} {:>12} {:>12} {:>7}",
                w.name,
                mips(args.insns, bare),
                mips(args.insns, wired),
                ratio(wired, bare),
            );
        }
    }
}

/// What keeps a wired local APIC alive for the length of a run: the core holds
/// only a weak reference to its controller.
type Keep = Option<Arc<dyn LocalController>>;

/// With `apic`, give `cpu` a local APIC the way a machine's realizer does: the
/// controller the APIC offers on the pin it drives, handed to the core on its
/// `intr` port.
fn wire_apic(cpu: &X86, apic: bool) -> Keep {
    if !apic {
        return None;
    }
    let apic = LocalApic::default_device();
    let intc = apic.local_controller("intr").expect("offered on `intr`");
    cpu.attach_local_controller("intr", Arc::downgrade(&intc));
    Some(intc)
}

/// One workload through the interpreter's `step` door.
fn run_step(w: &Workload, insns: u64, apic: bool) -> Duration {
    let (space, _ram) = differential::machine(&w.case);
    let cpu = differential::oracle(&w.case, space);
    let _apic = wire_apic(&cpu, apic);
    let start = Instant::now();
    for _ in 0..insns {
        cpu.step();
    }
    let took = start.elapsed();
    assert!(!cpu.is_halted(), "{}: the guest trapped", w.name);
    took
}

/// One workload through a whole core, in quanta of [`BUDGET`] ticks.
fn run_budget(w: &Workload, insns: u64, engine: Engine, apic: bool) -> Duration {
    let (space, _ram) = differential::machine(&w.case);
    let cpu = differential::oracle(&w.case, space).with_engine(engine);
    let _apic = wire_apic(&cpu, apic);
    let start = Instant::now();
    let mut left = insns;
    while left > 0 {
        let ticks = BUDGET.min(left);
        cpu.run_budget(ticks);
        left -= ticks;
    }
    let took = start.elapsed();
    assert!(
        !cpu.is_halted(),
        "{}: the guest trapped under {engine:?}",
        w.name
    );
    took
}

/// Millions of guest instructions per second, as a string.
fn mips(insns: u64, took: Duration) -> String {
    let secs = took.as_secs_f64();
    if secs <= 0.0 {
        return "-".into();
    }
    format!("{:.1} Mi/s", insns as f64 / secs / 1e6)
}

/// How much faster `other` ran than `base`, as a string.
fn ratio(base: Duration, other: Duration) -> String {
    if other.as_secs_f64() <= 0.0 {
        return "-".into();
    }
    format!("{:.2}x", base.as_secs_f64() / other.as_secs_f64())
}

/// The best of `reps` timed runs, after one warm-up.
fn best(reps: usize, mut f: impl FnMut() -> Duration) -> Duration {
    let _ = f();
    (0..reps.max(1)).map(|_| f()).min().unwrap_or_default()
}

// ---------------------------------------------------------------------------
// The workloads: rsemu-cpu-x86's `benches/x86_dispatch.rs`, which says what
// each one is for.
// ---------------------------------------------------------------------------

struct Workload {
    name: &'static str,
    case: Case,
}

/// `group 81 /ext r32, imm32`.
fn alu_imm(ext: u8, reg: u8, imm: u32) -> Vec<u8> {
    let mut out = vec![0x81, 0xc0 | (ext << 3) | reg];
    out.extend_from_slice(&imm.to_le_bytes());
    out
}

/// `jmp rel8`, backwards over `back` bytes counted from the end of the jump.
fn jmp_back(back: i8) -> Vec<u8> {
    vec![0xeb, back as u8]
}

fn workloads() -> Vec<Workload> {
    // Two windows inside the data segment, 2 KiB apart, so the copy loop's
    // pointers can be wrapped back into them with an `and` and an `or`.
    const SRC: u32 = DATA as u32;
    const DST: u32 = (DATA + 0x0800) as u32;

    let mut alu = Vec::new();
    alu.extend_from_slice(&[0x01, 0xc8]); // add eax, ecx
    alu.extend_from_slice(&[0x29, 0xd3]); // sub ebx, edx
    alu.extend_from_slice(&[0x31, 0xf7]); // xor edi, esi
    alu.extend_from_slice(&[0x21, 0xc5]); // and ebp, eax
    alu.extend_from_slice(&[0x09, 0xd9]); // or ecx, ebx
    alu.extend_from_slice(&[0x83, 0xc0, 0x03]); // add eax, 3
    let back = -(alu.len() as i32 + 2) as i8;
    alu.extend_from_slice(&jmp_back(back));
    alu.push(0xf4);

    let mut copy = Vec::new();
    copy.extend_from_slice(&[0x8a, 0x06]); // mov al, [esi]
    copy.extend_from_slice(&[0x88, 0x07]); // mov [edi], al
    copy.extend_from_slice(&[0x46]); // inc esi
    copy.extend_from_slice(&[0x47]); // inc edi
    copy.extend_from_slice(&alu_imm(4, 6, 0x7ff)); // and esi, 0x7ff
    copy.extend_from_slice(&alu_imm(4, 7, 0x7ff)); // and edi, 0x7ff
    copy.extend_from_slice(&alu_imm(1, 6, SRC)); // or  esi, SRC
    copy.extend_from_slice(&alu_imm(1, 7, DST)); // or  edi, DST
    let back = -(copy.len() as i32 + 2) as i8;
    copy.extend_from_slice(&jmp_back(back));
    copy.push(0xf4);

    let mut loads = Vec::new();
    loads.extend_from_slice(&[0x8b, 0x2b]); // mov ebp, [ebx]
    loads.extend_from_slice(&[0x8b, 0x29]); // mov ebp, [ecx]
    loads.extend_from_slice(&[0x8b, 0x2a]); // mov ebp, [edx]
    loads.extend_from_slice(&[0x8b, 0x2e]); // mov ebp, [esi]
    let back = -(loads.len() as i32 + 2) as i8;
    loads.extend_from_slice(&jmp_back(back));
    loads.push(0xf4);

    let mut branchy = Vec::new();
    branchy.extend_from_slice(&[0x39, 0xc8]); // cmp eax, ecx
    branchy.extend_from_slice(&[0x7c, 0x02]); // jl +2
    branchy.extend_from_slice(&[0x40, 0x40]); // inc eax ; inc eax
    branchy.extend_from_slice(&[0x39, 0xda]); // cmp edx, ebx
    branchy.extend_from_slice(&[0x75, 0x01]); // jne +1
    branchy.extend_from_slice(&[0x43]); // inc ebx
    branchy.extend_from_slice(&[0x83, 0xc0, 0x01]); // add eax, 1
    let back = -(branchy.len() as i32 + 2) as i8;
    branchy.extend_from_slice(&jmp_back(back));
    branchy.push(0xf4);

    // Four blocks in a cycle: each `jmp` is a direct transfer, so the exits are
    // patched four ways and a chained edge is a real edge.
    let mut chain = Vec::new();
    for _ in 0..4 {
        chain.extend_from_slice(&[0x40]); // inc eax
        chain.extend_from_slice(&[0xeb, 0x00]); // jmp +0 (to the next block)
    }
    let back = -(chain.len() as i32 + 2) as i8;
    chain.extend_from_slice(&jmp_back(back));
    chain.push(0xf4);

    vec![
        Workload {
            name: "alu-loop",
            case: Case::seeded(alu),
        },
        Workload {
            name: "memcpy",
            case: Case::new(copy)
                .with_reg(6, u64::from(SRC))
                .with_reg(7, u64::from(DST)),
        },
        Workload {
            name: "load-heavy",
            // Four pointers, three of them in a different page from the first,
            // so the TLB answers about several entries rather than one.
            case: Case::new(loads)
                .with_reg(3, DATA + 0x11)
                .with_reg(1, DATA + 0x400)
                .with_reg(2, DATA + 0x1000)
                .with_reg(6, DATA + 0x1800),
        },
        Workload {
            name: "branchy",
            case: Case::seeded(branchy),
        },
        Workload {
            name: "chain",
            case: Case::seeded(chain),
        },
    ]
}

struct Args {
    insns: u64,
    reps: usize,
}

impl Args {
    fn parse(mut argv: impl Iterator<Item = String>) -> Args {
        let mut out = Args {
            insns: 5_000_000,
            reps: 3,
        };
        while let Some(arg) = argv.next() {
            match arg.as_str() {
                "--insns" => {
                    if let Some(v) = argv.next().and_then(|v| v.parse().ok()) {
                        out.insns = v;
                    }
                }
                "--reps" => {
                    if let Some(v) = argv.next().and_then(|v| v.parse().ok()) {
                        out.reps = v;
                    }
                }
                // CI: prove every row still runs, not how fast.
                "--smoke" => {
                    out.insns = 20_000;
                    out.reps = 1;
                }
                _ => {}
            }
        }
        out
    }
}
