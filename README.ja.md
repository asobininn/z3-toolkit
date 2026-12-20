# z3-toolkit

[English](https://github.com/asobininn/z3-toolkit/blob/main/README.md) | 日本語

紙に書くように制約を書いて、Z3 に解かせる Rust のクレートです。

## スコープ

z3-toolkit は、パズルや組み合わせ問題のための制約モデリング DSL です。
読みやすさと、timeout しにくいことを優先して、扱う理論を意図的に絞っています。

- 有限の領域：量化子は、`Bool` や `Encodable` で定義した型などの有限の領域の上だけを動きます。
  整数と有理数は算術のために使用できます。
- 有限の構造：`Map` や `Set` などの有限の構造を組み合わせて、問題を表せます。
- 場合分け：非線形の式も書けますが、`match` の場合分けで線形の式に落とせます。
- 読みやすいマクロ：変数はそのまま書けます（`.clone()`・`&`・`*` は要りません）。

実数や未解釈関数など、解くことが難しくなりやすい理論は対象外です。

z3-toolkit は汎用の定理証明器を目指すものではありません。数学的な性質の一般的な証明には
Lean などの定理証明器を、具体的な問題のモデル化と求解には z3-toolkit を使うことを想定しています。

## クイックスタート

```shell
cargo add z3-toolkit
```

Z3 の共有ライブラリ（`libz3`）が必要です。システムに入っていない場合や古い場合は、
`vendored` を有効にすると Z3 をソースからビルドします（CMake と C++ コンパイラが必要で、時間がかかります）。

```shell
cargo add z3-toolkit -F vendored
```

```rust
use z3_toolkit::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Person { Alice, Bob, Carol }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Encodable)]
enum Hand { Rock, Scissors, Paper }

use {Hand::*, Person::*};

fn beats(p: Term<Hand>, q: Term<Hand>) -> Prop {
    prop!(match p {
        Rock => q == Scissors,
        Scissors => q == Paper,
        Paper => q == Rock,
    })
}

fn main() -> Result<(), Failure> {
    let people = Person::all();
    let hand = people.fresh_map("hand", &Hand::all());
    let mut s = Solver::new();

    // Procedural: loops and conditions, as in plain Rust
    constraints!(s;
        for p in [Alice, Bob] {
            hand[p] != Rock,
        }
    );

    // Mathematical: everyone beats someone,
    constraints!(s;
        // ∀p ∃q. beats(hand(p), hand(q)). beats(hand(p), hand(q))
        forall(p in people)
        exists(q in people)
        { beats(hand[p], hand[q]) },
        beats(hand[Bob], hand[Alice])
    );

    println!("{:?}", s.solve()?.get(&hand)?);
    // {Alice: Paper, Bob: Scissors, Carol: Rock}
    Ok(())
}
```

### その他の例

| 例 | 内容 | 使っている機能 |
| --- | --- | --- |
| [choose_member](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/choose_member.rs) | 予算と相性の制約下での、最強チームの編成 | `fresh_set`、`implies`、最大化 |
| [crack_safe](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/crack_safe.rs) | 正直者は3人に1人。証言に合う3桁の暗証番号を全列挙 | `distinct`、`exists_one`、`solve_all` |
| [find_culprit](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/find_culprit.rs) | 4人の容疑者の証言から、真犯人を特定 | enum の変数、`x in [..]` |
| [egyptian_fraction](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/egyptian_fraction.rs) | 1 を、相異なる3つの単位分数の和で表す | `/` の結果が ℚ、`increasing`、`solve_all` |
| [group](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/group.rs) | 群の公理だけから、最小の非可換群を発見 | 重ねた `forall` / `exists` |
| [jug](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/jug.rs) | 3L と 5L の水差しで 4L を量る、最短の手順 | 状態遷移、enum の変数への `match` |
| [knapsack](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/knapsack.rs) | 重量制限のもとで価値を最大化する、ナップサック問題 | 添字集合、最大化 |
| [magic_square](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/magic_square.rs) | 1 を上段の中央に置いた、3×3 の魔方陣 | マスと数の `equiv`、逆写像の値が配列 |
| [n_queen](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/n_queen.rs) | 互いに利きのない、8クイーンの配置 | `fresh_map`、`all_different`、ガード付き `forall` |
| [order_tasks](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/order_tasks.rs) | 依存グラフを満たす、タスク順序の全列挙 | グラフ、依存する生成子 |
| [race](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/race.rs) | 1位と最下位の手がかりから、レースの勝者を推理 | `equiv` と逆写像 |
| [timetable](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/timetable.rs) | unsat core で、衝突する時間割の規則を特定 | ラベル、unsat core |
| [watchtowers](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/watchtowers.rs) | 円い島を見張る、最少の見張り塔の配置 | 自作の `Domain` と `Finite` |
| [zebra](https://github.com/asobininn/z3-toolkit/blob/main/crates/z3-toolkit/examples/zebra.rs) | 5つの全単射で解く、ゼブラパズル（ヒントは番号つき） | 複数の `equiv`、合成 `>>` |

`cargo run -p z3-toolkit --example <name>` で実行できます。
