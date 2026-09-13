def main [article: string] {
    cargo build --release --bin $article;
    cp $"target/riscv32imc-esp-espidf/release/($article)" bin
}
