use std::collections::{ HashMap, HashSet };
use std::fs;
use anyhow::Result;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Vocab(HashMap<String, u32>);

fn load_vocab(path: &str) -> Result<HashMap<String, u32>> {
  let file = fs::read_to_string(path)?;
  let vocab: Vocab = serde_json::from_str(&file)?;

  Ok(vocab.0)
}

fn load_merges(path: &str) -> Result<Vec<(String, String)>> {
  let contents: String = fs::read_to_string(path)?;
  let lines: Vec<(String, String)> = contents
    .lines()
    .filter(|l| !l.starts_with('#'))
    .map(|line| {
      let mut parts = line.split_whitespace();

      (parts.next().unwrap().to_string(), parts.next().unwrap().to_string())
    })
    .collect();

  Ok(lines)
}

fn bpe(word: &str, vocab: &HashMap<String, u32>, merges: &[(String, String)]) -> Vec<String> {
  let mut tokens: Vec<String> = word.chars().map(|c| c.to_string()).collect();
  let mut merge_set: HashSet<(String, String)> = merges.iter().cloned().collect::<HashSet<_>>();

  loop {
    let mut merged = false;
    let mut i = 0;
    while i < tokens.len() - 1 {
      let pair = (tokens[i].clone(), tokens[i + 1].clone());
      if merge_set.contains(&pair) {
        let new_token = format!("{}{}", pair.0, pair.1);
        tokens.splice(i..=i + 1, [new_token]);
        merged = true;
        break;
      }
      i += 1;
    }
    if !merged {
      break;
    }
  }

  tokens
}

fn encode(text: &str, vocab: &HashMap<String, u32>, merges: &[(String, String)]) -> Vec<u32> {
  let mut result = Vec::new();
  for word in text.split_whitespace() {
    let bpe_tokens = bpe(word, vocab, merges);
    for token in bpe_tokens {
      if let Some(&id) = vocab.get(&token) {
        result.push(id);
      } else {
        // unknown token fallback
        result.push(0);
      }
    }
  }
  result
}

fn main() -> Result<()> {
    println!("Hello, world!");
    let vocab = load_vocab("vocab.json").expect("Failed to load vocab");
    let merges = load_merges("merges.txt").expect("Failed to load merges");
    let input = "Hello world";
    let ids = encode(input, &vocab, &merges);

    println!("Input: '{}'", input);
    println!("Token IDs: {:?}", ids);

    Ok(())
}
