# music-cli — сборка форка для Windows

Это форк [noobsera13-hash/music-cli](https://github.com/noobsera13-hash/music-cli) на базе `v0.5.0`. Проект распространяется по [лицензии MIT](https://github.com/julyextra/music-cli/blob/fork-v0.5.0.1/LICENSE).

## Что исправлено

- У треков SoundCloud загружаются обложки, когда аудио воспроизводится из локального кэша.
- Windows-консоль с поддержкой цвета корректно распознаётся даже при `TERM=dumb`. Для явного запуска в цвете есть команда `music --color`.
- Шкала и перемотка кэшированных SoundCloud AAC используют полную длительность трека вместо длительности первого фрагмента.

## Установка на Windows x64

1. Скачай `music.exe` и `SHA256SUMS` со [страницы релизов форка](https://github.com/julyextra/music-cli/releases/latest).
2. Открой PowerShell в папке загрузки. Сравни SHA-256 файла с первой колонкой в `SHA256SUMS`.

   ```powershell
   Get-FileHash -Algorithm SHA256 -LiteralPath .\music.exe
   Get-Content -LiteralPath .\SHA256SUMS
   ```

3. Запусти плеер.

   ```powershell
   .\music.exe
   ```

Чтобы запускать его командой `music` из любой папки, положи `music.exe` в папку, указанную в пользовательской переменной `PATH`. Если `music` уже установлен, командой ниже можно узнать его путь. Закрой плеер, сохрани копию старого файла и замени его скачанной сборкой.

```powershell
(Get-Command music -CommandType Application).Source
```

`G` переключает режим обложки. Если терминал не поддерживает HD-графику, плеер показывает обложку в цветном режиме Pixel. Доступ к SoundCloud открывается на вкладке `5`, вход в аккаунт — клавишей `L`.

## Сборка из исходников

Понадобятся Rust и инструменты сборки Visual Studio с C++ и Windows SDK.

```powershell
git clone --branch fork-v0.5.0.1 https://github.com/julyextra/music-cli.git
Set-Location music-cli
cargo test --locked
cargo build --locked --release
.\target\release\term-player.exe
```
