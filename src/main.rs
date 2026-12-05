// このコードは、以下のリポジトリで公開しているコード類を利用しています。
// https://github.com/ozy4dm/atcoder-rust-template-public
// itertools: 配列の組合せ・順列・連続要素のグループ化などを簡潔に書ける。
#[allow(unused_imports)]
use itertools::Itertools;
// either: 2種類の結果を Either::Left / Right でまとめて扱える。
#[allow(unused_imports)]
use either::Either;
// proconio: input! で数値・配列・文字列を型付きで読み取る。Usize1 は1始まりの番号を0始まりに直す。
#[allow(unused_imports)]
use proconio::{input, marker::{Chars, Usize1}};
// ac-library-rs: Dsu は連結成分の管理、pow_mod は「底^指数を法で割った余り」の計算に使う。
// pow_mod(底: i64, 指数: i64, 法: u32) -> u32。指数は0以上、法は1以上2^31以下。
// 例: pow_mod(2, 10, 1_000_000_007) == 1024
// ModInt998244353: 998244353 を法とする加減乗除や累乗に使う。
// 例: ModInt998244353::new(2).pow(10).val() == 1024
// ModInt1000000007: 法が 1_000_000_007 の問題に使う。例: (ModInt1000000007::new(3) / 2).val() == 500000005
// inv_mod: x * y ≡ 1 (mod m) となる y。例: inv_mod(3, 7) == 5（3と7は互いに素）
// crt: 複数の余りの条件をまとめる。例: crt(&[2, 3], &[3, 5]) == (8, 15)
// floor_sum: Σ_{i=0}^{n-1} floor((a*i+b)/m)。例: floor_sum(6, 5, 4, 3) == 13
#[allow(unused_imports)]
use ac_library::{crt, floor_sum, inv_mod, pow_mod, Dsu, ModInt1000000007, ModInt998244353};
// superslice: ソート済み配列の lower_bound / upper_bound で二分探索できる。
#[allow(unused_imports)]
use superslice::Ext;
// num-integer: 整数の最大公約数・最小公倍数などに使う。
// 例: 12_i64.gcd(&18) == 6、12_i64.lcm(&18) == 36
// 例: (-7_i64).div_floor(&3) == -3（負数でも数学的な床関数になる）
#[allow(unused_imports)]
use num_integer::Integer;
// rustc-hash: FxHashMap / FxHashSet で高速なハッシュ表・集合を使える。
#[allow(unused_imports)]
use rustc_hash::{FxHashMap, FxHashSet};
// Reverse: BinaryHeap を小さい値から取り出す優先度付きキューにできる。
#[allow(unused_imports)]
use std::cmp::Reverse;
// 標準ライブラリ: 集合・辞書・キュー・優先度付きキューを必要に応じて使う。
#[allow(unused_imports)]
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    // 入力形式に合わせて、必要な行だけ自分で有効にして書き換える。
    // input! {
    //     n: usize,
    //     a: [i64; n],
    // }
}
