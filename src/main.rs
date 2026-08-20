use std::io;

#[derive(Debug, Clone)]
enum Ling{
    Number(f64),
    Add,
    Sub,
    Mul,
    Div,
    LParen,
    RParen,
}

//先拆分
fn caifen(f: &str) -> Result<Vec<Ling>, String>{//caifen是函数本身，而f是传进来带拆分的算式字符串
    let mut ku1:Vec<Ling> = Vec::new();
    let mut huanchong = String ::new();//数字缓冲，存放数字

    for cai in f.chars(){//cai就是每轮循环拿出的字符
        match cai {
            '0'..='9' | '.' => {
                huanchong.push(cai);
            }
            '+' | '-' | '*' | '/' | '(' | ')' => {
                if !huanchong.is_empty() {
                    let zhuanhuan: f64 = huanchong.parse().map_err(|_| format!("无效: {}", huanchong))?;
                    
                    ku1.push(Ling::Number(zhuanhuan));
                    huanchong.clear();
                }
                let op = match cai {
                    '+' => Ling::Add,
                    '-' => Ling::Sub,
                    '*' => Ling::Mul,
                    '/' => Ling::Div,
                    '(' => Ling::LParen,
                    ')' => Ling::RParen,
                    _ => unreachable!(),
                };
                ku1.push(op);
            }
            ' ' | '\t' => {}
            _ => return Err(format!("非字符串: {}", cai)),
        }
    }

    if  !huanchong.is_empty() {
        let zhuanhuan: f64 = huanchong.parse().map_err(|_| format!("无效数字: {}", huanchong))?;
        ku1.push(Ling::Number(zhuanhuan));
    }

    Ok(ku1)
}

fn youxian(op:&Ling) -> u8{
    match op{
        Ling::Add | Ling::Sub => 1,
        Ling::Mul | Ling::Div => 2,
        _ => 0,
    }
}

fn cifazuanhuan(ku1: &[Ling]) -> Result<Vec<Ling>, String> {
    let mut shuzu: Vec<_> = Vec::new();//存放处理完的值
    let mut zhan: Vec<_> = Vec::new();//栈，临时存放，后进先出

    for lingpai in ku1{
        match lingpai{
            Ling::Number(_) => {
                shuzu.push(lingpai.clone());
            }
            Ling::LParen => {
                zhan.push(lingpai.clone());
            }
            Ling::RParen => {
                loop{
                    let youkuohao = zhan.pop().ok_or("括号不匹配")?;
                    if matches!(youkuohao,Ling::LParen){
                        break;
                    }else{
                        shuzu.push(youkuohao);
                    }
                }
            }
            Ling::Add | Ling::Sub | Ling::Mul | Ling::Div => {
                while let Some(youkuohao) = zhan.last(){
                    if!matches!(youkuohao, Ling::LParen)&&youxian(youkuohao) >= youxian(lingpai){
                        shuzu.push(zhan.pop().unwrap());
                    }else{
                        break;
                    }
                }
                zhan.push(lingpai.clone());
            }
        }
    }
    while let Some(op) = zhan.pop(){
        if matches!(op, Ling::LParen){
            return Err("括号不匹配".to_string());
        }
        shuzu.push(op);
    }
    Ok(shuzu)
}

fn jisuan(qiepian:&[Ling]) -> Result<f64, String> {
    let mut ku2 = Vec::new();
    for lingpai in qiepian{
        match lingpai{
            Ling::Number(n) => ku2.push(*n),
            Ling::Add | Ling::Sub | Ling::Mul | Ling::Div =>{
                let b = ku2.pop().ok_or("表达错误")?;
                let a =ku2.pop().ok_or("错误")?;
                let jieguo = match lingpai{
                    Ling::Add => a + b,
                    Ling::Sub => a - b,
                    Ling::Mul => a * b, 
                    Ling::Div => {
                        if b == 0.0{
                            return Err("除数不能为0")?;
                        }
                        a / b
                    }
                    _ => unreachable!(),
                };
                ku2.push(jieguo);
            }
            Ling::LParen | Ling::RParen => return Err("不该出现".to_string()),
        }
    }
    if ku2.len() != 1{
        return Err("表达式错误".to_string());
    }
    Ok(ku2[0])
}

fn fenxi(ku1: &[Ling]) -> Result<f64, String> {
    let qiepian = cifazuanhuan(ku1)?;
    jisuan(&qiepian)
}
fn diaoyong(line:&str) -> Result<f64, String> {
    let ku1 = caifen(line)?;
    let jieguo = fenxi(&ku1);
    jieguo
}


fn main(){
    println!("输入 exit 推出");

    loop {
        print!("> ");
        let mut put = String::new();
        io::stdin().read_line(&mut put).expect("输入失败");
        let s = put.trim();
        if s.eq_ignore_ascii_case("exit"){
            println!("推出");
            break;
        }
        match diaoyong(s){
            Ok(v) => println!("结果 = {}", v),
            Err(e) => println!("错误: {}", e),
        }
    }
}