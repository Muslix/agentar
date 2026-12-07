//! Runs the built `lm-spike` binary on an invented tiny model and invented JSON lines.
// Cargo builds this file for tests only; the attribute tells clippy, so helpers may unwrap,
// expect, panic and index like the tests themselves (clippy.toml).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn lm_spike(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lm-spike"))
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("lm-spike")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The characters GPT-2 writes for the bytes 0 to 255.
fn byte_chars() -> Vec<char> {
    let mut extra = 256;
    (0..=255_u32)
        .map(|b| {
            let printable = matches!(b, 33..=126 | 161..=172 | 174..=255);
            let code = if printable { b } else { extra };
            extra = extra.wrapping_add(u32::from(!printable));
            char::from_u32(code).unwrap()
        })
        .collect()
}

/// Pseudo-random bfloat16 values in [−`size`, `size`] from a fixed seed, `base` added.
fn values(seed: &mut u64, count: usize, size: f32, base: f32) -> Vec<u8> {
    (0..count)
        .flat_map(|_| {
            *seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let unit = f32::from(u16::try_from(*seed >> 48).unwrap()) / 32768.0 - 1.0;
            let bits = (base + unit * size).to_bits() >> 16;
            u16::try_from(bits).unwrap().to_le_bytes()
        })
        .collect()
}

/// A tiny Llama model with 8 dimensions, 2 layers, 2 heads sharing 1 key-value head and a
/// vocabulary of the 256 bytes plus "Ġt" and "he".
fn tiny_model(dir: &Path) {
    let config = r#"{"hidden_size":8,"intermediate_size":12,"num_attention_heads":2,"num_hidden_layers":2,"num_key_value_heads":1,"rms_norm_eps":1e-05,"rope_theta":10000.0,"vocab_size":258}"#;
    fs::write(dir.join("config.json"), config).unwrap();
    let mut vocab: Vec<String> = byte_chars()
        .iter()
        .enumerate()
        .map(|(i, c)| format!("\"{c}\":{i}"))
        .collect();
    vocab.push("\"Ġt\":256,\"he\":257".into());
    let vocab = format!("{{{}}}", vocab.join(","))
        .replace("\"\"\"", "\"\\\"\"")
        .replace("\"\\\":", "\"\\\\\":");
    fs::write(dir.join("vocab.json"), vocab).unwrap();
    fs::write(dir.join("merges.txt"), "#version: 0.2\nĠ t\nh e\n").unwrap();
    let mut tensors = vec![(
        "model.embed_tokens.weight".to_string(),
        vec![258, 8],
        0.5,
        0.0,
    )];
    for layer in 0..2 {
        let name = |part: &str| format!("model.layers.{layer}.{part}.weight");
        tensors.extend([
            (name("input_layernorm"), vec![8], 0.2, 1.0),
            (name("self_attn.q_proj"), vec![8, 8], 0.5, 0.0),
            (name("self_attn.k_proj"), vec![4, 8], 0.5, 0.0),
            (name("self_attn.v_proj"), vec![4, 8], 0.5, 0.0),
            (name("self_attn.o_proj"), vec![8, 8], 0.5, 0.0),
            (name("post_attention_layernorm"), vec![8], 0.2, 1.0),
            (name("mlp.gate_proj"), vec![12, 8], 0.5, 0.0),
            (name("mlp.up_proj"), vec![12, 8], 0.5, 0.0),
            (name("mlp.down_proj"), vec![8, 12], 0.5, 0.0),
        ]);
    }
    tensors.push(("model.norm.weight".into(), vec![8], 0.2, 1.0));
    let mut seed = 52;
    let mut header = Vec::new();
    let mut data = Vec::new();
    for (name, shape, size, base) in tensors {
        let bytes = values(&mut seed, shape.iter().product(), size, base);
        header.push(format!(
            "\"{name}\":{{\"dtype\":\"BF16\",\"shape\":{shape:?},\"data_offsets\":[{},{}]}}",
            data.len(),
            data.len().wrapping_add(bytes.len())
        ));
        data.extend(bytes);
    }
    let header = format!("{{{}}}", header.join(","));
    let mut file = u64::try_from(header.len()).unwrap().to_le_bytes().to_vec();
    file.extend(header.as_bytes());
    file.extend(data);
    fs::write(dir.join("model.safetensors"), file).unwrap();
}

#[test]
fn strings_takes_the_long_values_of_every_jsonl_file() {
    let dir = scratch("strings");
    fs::create_dir_all(dir.join("in/sub")).unwrap();
    fs::write(
        dir.join("in/b.jsonl"),
        "{\"key that is long\":\"the first long value\",\"n\":1}\n",
    )
    .unwrap();
    fs::write(
        dir.join("in/sub/a.jsonl"),
        "{\"t\":\"short\"}\n{\"t\":\"then the other long value\"}\n",
    )
    .unwrap();
    fs::write(
        dir.join("in/notes.txt"),
        "\"not read at all, it is no jsonl\"",
    )
    .unwrap();
    let out = dir.join("strings.txt");
    let run = lm_spike(&[
        "strings",
        dir.join("in").to_str().unwrap(),
        out.to_str().unwrap(),
        "--min",
        "10",
    ]);
    assert_eq!(text(&run.stdout), "strings: files 2, strings 2, bytes 47\n");
    assert_eq!(
        fs::read(&out).unwrap(),
        b"the first long value\nthen the other long value\n"
    );
    let missing = lm_spike(&[
        "strings",
        dir.join("none").to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(text(&missing.stderr).starts_with("lm-spike: "));
    let unwritable = lm_spike(&[
        "strings",
        dir.join("in").to_str().unwrap(),
        dir.to_str().unwrap(),
    ]);
    assert_eq!(unwritable.status.code(), Some(1));
}

/// Runs `bits` on the tiny model and returns stdout without the speed line. The digest is the
/// same on every CPU: CI checks it on other machines than the one that wrote it.
fn bits(dir: &Path, extra: &[&str]) -> String {
    let model = dir.join("model");
    let input = dir.join("text.txt");
    let mut args = vec![
        "bits",
        model.to_str().unwrap(),
        input.to_str().unwrap(),
        "--window",
        "16",
    ];
    args.extend(extra);
    let run = lm_spike(&args);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let out = text(&run.stdout);
    assert!(out.lines().last().unwrap().starts_with("speed: threads "));
    out.lines()
        .filter(|line| !line.starts_with("speed:"))
        .map(|line| format!("{line}\n"))
        .collect::<Vec<_>>()
        .concat()
}

#[test]
fn bits_gives_the_same_numbers_on_any_number_of_threads() {
    let dir = scratch("bits");
    fs::create_dir_all(dir.join("model")).unwrap();
    tiny_model(&dir.join("model"));
    fs::write(
        dir.join("text.txt"),
        "the tests check the bits of the text\n".repeat(3),
    )
    .unwrap();
    let expected = "model: parameters 3434, vocabulary 258, int8 weights\n\
        text: bytes 111, tokens 87, bytes without a token 0, decodes back true\n\
        measured: windows 6 of 16 tokens, tokens 87, bytes 111\n\
        bits: 784, bits/byte 7.0661, bits/token 9.0153\n\
        digest: 6097f0d188bc9cb3\n";
    let one = bits(&dir, &["--threads", "1"]);
    assert_eq!(one, expected);
    assert_eq!(bits(&dir, &["--threads", "3"]), expected);
    let selected = dir.join("selected.txt");
    let some = bits(
        &dir,
        &["--windows", "2", "--selected", selected.to_str().unwrap()],
    );
    assert!(
        some.contains("measured: windows 2 of 16 tokens, tokens 32, "),
        "{some}"
    );
    let length = fs::read(&selected).unwrap().len();
    assert!(
        some.contains(&format!(", tokens 32, bytes {length}\n")),
        "{some}"
    );
}

#[test]
fn bits_names_what_it_cannot_read() {
    let dir = scratch("errors");
    let run = lm_spike(&[
        "bits",
        dir.join("model").to_str().unwrap(),
        dir.join("text.txt").to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(text(&run.stderr).starts_with("lm-spike: "));
    assert!(text(&run.stderr).contains("vocab.json"));
    fs::create_dir_all(dir.join("model")).unwrap();
    tiny_model(&dir.join("model"));
    fs::write(dir.join("text.txt"), "some text").unwrap();
    let (model, input) = (dir.join("model"), dir.join("text.txt"));
    let args = ["bits", model.to_str().unwrap(), input.to_str().unwrap()];
    let unwritable = lm_spike(&[&args[..], &["--selected", dir.to_str().unwrap()]].concat());
    assert_eq!(unwritable.status.code(), Some(1));
    fs::write(dir.join("model/config.json"), "{}").unwrap();
    let run = lm_spike(&args);
    assert!(text(&run.stderr).starts_with("lm-spike: config.json: missing field"));
}
