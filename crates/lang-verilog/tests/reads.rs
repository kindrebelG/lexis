use lexis_lang_verilog::Verilog;
use lexis_model::Model;
use lexis_tree::{outline, Files, Kind, Language};
use std::collections::BTreeMap;

const COUNTER: &str = r#"
`include "widths.vh"
import pk::*;

module counter #(parameter W = 8) (input wire clk, output reg [W-1:0] q, bus_if.m bus);
  localparam TOP = 3;
  typedef enum logic { IDLE, RUN } state_e;
  state_e state;
  wire next;
  adder #(.W(W)) add0 (.a(q), .y(next));
  adder add1 (q, next), add2 (q, next);

  function automatic int twice(input int x);
    return x + x;
  endfunction

  always @(posedge clk) begin
    if (state == RUN && !bus.stop) q <= twice(q);
    case (state)
      IDLE: state <= RUN;
      default: $readmemh("a.hex", q);
    endcase
    $display("%d", q);
  end
endmodule
"#;

#[test]
fn a_file_becomes_a_neutral_tree() {
    let unit = Verilog.read("counter.sv", COUNTER).unwrap();
    assert!(!unit.partial);
    assert_eq!(outline(&unit).trim(), r#"
pass on * from widths.vh
use * from pk
use bus_if from bus_if
use adder from adder
open type counter
  open takes W
  open takes clk
  open takes q
  open takes bus: bus_if
  constant TOP
  choice state_e
    variant IDLE
    variant RUN
  field state: state_e
  field next
  field add0
    make adder
  field add1
    make adder
  field add2
    make adder
  function twice
    takes x
    return
  do
    if
      change this.q
        call this.twice
    match
      change this.state
      call $readmemh
"#.trim());
    assert!(Verilog.outside().used_by(&unit).contains("$readmemh"));
}

struct Memory(BTreeMap<&'static str, &'static str>);

impl Files for Memory {
    fn has(&self, path: &str) -> bool {
        self.0.contains_key(path)
    }
    fn read(&self, path: &str) -> Option<String> {
        self.0.get(path).map(|s| s.to_string())
    }
    fn named(&self, file: &str) -> Vec<String> {
        self.0.keys().filter(|p| p.rsplit('/').next() == Some(file)).map(|p| p.to_string()).collect()
    }
    fn inside(&self, dir: &str) -> Vec<String> {
        self.0.keys().filter(|p| p.rsplit_once('/').map_or("", |(d, _)| d) == dir).map(|p| p.to_string()).collect()
    }
    fn ending(&self, end: &str) -> Vec<String> {
        self.0.keys().filter(|p| p.ends_with(end)).map(|p| p.to_string()).collect()
    }
}

fn model(files: &Memory) -> Model {
    Model::read(files.0.keys().map(|p| p.to_string()).collect(), files, &[&Verilog])
}

/// (target file, target name) of every use one file makes of another.
fn uses(model: &Model, file: &str) -> Vec<(String, String)> {
    let mut used: Vec<(String, String)> = model.links.iter()
        .filter(|l| model.paths[l.from.file as usize] == file && l.to.file != l.from.file)
        .map(|l| (model.paths[l.to.file as usize].clone(), model.name(l.to).to_string()))
        .collect();
    used.sort();
    used.dedup();
    used
}

#[test]
fn instances_packages_and_includes_are_linked_across_files() {
    let files = Memory(BTreeMap::from([
        // Neither file is named after what it declares.
        ("lib/parts.v", "module adder(input [7:0] a, output [7:0] y); wire carry; endmodule\nmodule unused; endmodule"),
        ("lib/shared.sv", "package pk;\n  localparam N = 4;\n  typedef enum logic { OFF, ON } mode_e;\n  typedef struct packed { logic hot; } flags_t;\nendpackage"),
        ("inc/widths.vh", "parameter WIDTH = 8;"),
        ("rtl/top.sv", "`include \"widths.vh\"\nimport pk::*;\nmodule top;\n  mode_e mode;\n  flags_t f;\n  wire [WIDTH-1:0] a;\n  adder u (.a(a), .y());\n  missing m ();\n  initial begin mode = ON; if (f.hot) a = N; u.carry = 0; end\nendmodule"),
        ("rtl/named.sv", "module named; wire x = pk::OFF; pk::mode_e m; endmodule"),
    ]));
    let model = model(&files);
    let of = |found: &[(&str, &str)]| found.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
    assert_eq!(uses(&model, "rtl/top.sv"), of(&[
        ("inc/widths.vh", "WIDTH"),
        ("lib/parts.v", "adder"),
        ("lib/parts.v", "carry"),
        ("lib/shared.sv", "N"),
        ("lib/shared.sv", "ON"),
        ("lib/shared.sv", "flags_t"),
        ("lib/shared.sv", "hot"),
        ("lib/shared.sv", "mode_e"),
    ]));
    assert_eq!(uses(&model, "rtl/named.sv"), of(&[("lib/shared.sv", "OFF"), ("lib/shared.sv", "mode_e")]));
}

#[test]
fn of_modules_with_one_name_only_a_nearer_one_is_meant() {
    let files = Memory(BTreeMap::from([
        ("a/ram.v", "module ram; endmodule"),
        ("b/ram.v", "module ram; endmodule"),
        ("a/top.v", "module top_a; ram r(); endmodule"),
        ("c/top.v", "module top_c; ram r(); endmodule"),
    ]));
    let model = model(&files);
    assert_eq!(uses(&model, "a/top.v"), [("a/ram.v".to_string(), "ram".to_string())]);
    // Neither is nearer: nothing is guessed.
    assert!(uses(&model, "c/top.v").is_empty());
}

#[test]
fn a_port_is_part_of_its_module_and_a_signal_is_not_another_files_name() {
    let files = Memory(BTreeMap::from([
        ("pk.sv", "package pk; localparam busy = 1; endpackage"),
        ("top.sv", "import pk::*;\nmodule top; wire busy; wire x = busy; endmodule"),
    ]));
    let model = model(&files);
    assert!(uses(&model, "top.sv").is_empty());
    assert!(model.links.iter().any(|l| model.kind(l.to) == Kind::Field && model.name(l.to) == "busy"));
}

#[test]
fn what_is_left_out_is_left_out() {
    let unit = Verilog.read("a.v", "`define W 8\nmodule a; and g(y, p, q); assert property (@(posedge c) p); endmodule").unwrap();
    assert_eq!(outline(&unit).trim(), "open type a");
    // The same ending as another language's: nothing is made of it.
    assert!(Verilog.read("Proof.v", "Theorem plus_O : forall n, n + 0 = n.\nProof. induction n. Qed.\n").is_none());
}
