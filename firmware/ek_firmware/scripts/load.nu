def main [article: string] {
    espflash flash $"./bin/($article)" --monitor
}
