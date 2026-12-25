# music-cli для Windows

Это форк [noobsera13-hash/music-cli](https://github.com/noobsera13-hash/music-cli).

## Установка на Windows x64

1. Скачай [music.exe](https://github.com/julyextra/music-cli/releases/latest/download/music.exe). На [странице релиза](https://github.com/julyextra/music-cli/releases/latest) есть файл `SHA256SUMS` для проверки загрузки.
2. Открой PowerShell в папке с файлом и запусти плеер.

   ```powershell
   .\music.exe
   ```

Если папка с `music.exe` уже добавлена в `PATH`, запускай плеер командой `music` из любой папки.

## HD-обложки в Windows Terminal

1. Установи Windows Terminal.

   ```powershell
   winget install --id Microsoft.WindowsTerminal --exact --source winget
   ```

2. Открой **Windows Terminal** через меню «Пуск» и выбери вкладку **PowerShell** внутри него.
3. Запусти `music`, если он в `PATH`, или `.\music.exe` из папки с файлом.
4. В плеере нажимай **G**, пока сверху не появится `g:hd`.

Windows Terminal поддерживает графику Sixel начиная с версии 1.22. Если плеер показывает `g:hd>pixel`, терминал не подтвердил графический режим HD. [Заметки к выпуску Windows Terminal 1.22](https://github.com/microsoft/terminal/discussions/18516)

![Демонстрация HD-обложек в Windows Terminal](assets/hd-covers-demo.gif)
