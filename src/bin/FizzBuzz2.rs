use proconio::input;

type Int = isize;
type UInt = usize;
type Shosuu = f64;

macro_rules! rep {
    ($start:expr, $end:expr, $body:block) => {
        for _ in $start..$end {
            $body
        }
    };
}

macro_rules! rep_as {
    ($var: ident, $start:expr, $end:expr, $body:block) => {
        for $var in $start..$end {
            $body
        }
    };
}

macro_rules! rep_equal {
    ($start:expr, $end:expr, $body:block) => {
        for i in $start..=$end {
            let _ = i;
            $body
        }
    };
}

macro_rules! rep_equ_as {
    ($var: ident, $start:expr, $end:expr, $body:block) => {
        for $var in $start..=$end {
            $body
        }
    };
}

fn custom_judge(num: UInt, comb: Vec<(UInt, String)>) -> String {
    let mut output: String = String::new();
    rep_as!(i, 0, comb.len(), {
        if num % comb[i].0 == 0 {
            output = format!("{}{}", output, comb[i].1);
        }
    });
    if output == String::new() {
        output = num.to_string();
    }
    output
}

fn main() {
    println!("カスタムFizzBuzzの種類の数を入力してください。");
    input! {
        comb_amount: UInt
    }

    println!("カスタムFizzBuzzを「数 文字列」の半角スペース区切りで入力してください。");
    println!("例: 3 Fizz");
    let mut comb: Vec<(UInt, String)> = Vec::new();
    rep!(0, comb_amount, {
        input! {
            num: UInt,
            string: String
        }
        comb.push((num, string));
    });

    println!("カスタムFizzBuzzで判定する範囲を空白区切りで入力してください。(0から4294967295まで)");
    input! {
        start: UInt,
        end: UInt
    }

    rep_equ_as!(i, start, end, {
        println!("{}", custom_judge(
            i,
            comb.clone()
        ));
    });
}
