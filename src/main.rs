use std::io;

//Este programa le uma linha de entrada e mostra ela na tela

fn main(){
    let mut entrada = String::new();
    println!("Digite algo");

    io::stdin()
        .read_line(&mut entrada) 
        .expect("Falha ao ler entrada");
    let entrada = entrada.trim(); // remove \n e espaço

    println!("Voce digitou {}", entrada);

// começo do estudo em ownership
    let s1 = String::from("Rust é proximo do C");
    let s2 = String::from("Meu dado");

    println!("Conteudo de s1 {}",s1);

// passando a referencia da string para n modificar o ownership

    receber_dados(&s2);

    println!("ainda tenho o dado? {}", s2);

    let s3 = String::from("Dado2");

    let s4 = devolver_dados(s3);

    println!("dado : {}",s4);

}

// passando a string por referencia assim não modificamos o Ownership
// usar s :&str para receber referencia de strings

fn receber_dados(s:&str){
    println!("Processando ... {}", s);
}
fn devolver_dados(s:String)-> String{
    println!("dado : {}",s);

    s
}