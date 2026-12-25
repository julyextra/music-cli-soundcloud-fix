# music-cli для Windows

Это форк [noobsera13-hash/music-cli](https://github.com/noobsera13-hash/music-cli).

## Установка на Windows x64

1. Скачай [music.exe](https://github.com/julyextra/music-cli/releases/latest/download/music.exe). На [странице релиза](https://github.com/julyextra/music-cli/releases/latest) есть файл `SHA256SUMS` для проверки загрузки.
2. Открой PowerShell в папке с файлом и запусти плеер.

   ```powershell
   .\music.exe
   ```

Если папка с `music.exe` уже добавлена в `PATH`, запускай плеер командой `music` из любой папки.

## Быстрое обновление уже установленного плеера

Если команда `music` уже работает в PowerShell, закрой плеер и вставь весь блок. Он установит сборку `fork-v0.5.0.1`, проверит SHA-256 и сохранит предыдущий EXE рядом с новым.

```powershell
& {
    $ErrorActionPreference = 'Stop'
    $music = (Get-Command music.exe -CommandType Application).Source
    if ((& $music --version) -notmatch '^music-cli ') {
        throw 'В PATH найден другой music.exe.'
    }

    $download = "$music.$([guid]::NewGuid().ToString('N')).new"
    $backup = "$music.before-fork-$(Get-Date -Format yyyyMMdd-HHmmssfff).bak"
    try {
        $url = 'https://github.com/julyextra/music-cli/releases/download/fork-v0.5.0.1/music.exe'
        Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $download
        $expected = '3e64f956247fe66139f7f16d5234ddf76c3845c5a772dfb7e2378e1fcfb601fe'
        if ((Get-FileHash -LiteralPath $download -Algorithm SHA256).Hash -ne $expected) {
            throw 'SHA-256 не совпал. Обновление остановлено.'
        }

        [IO.File]::Replace($download, $music, $backup)
        "Готово. Копия старой версии: $backup"
    }
    finally {
        Remove-Item -LiteralPath $download -ErrorAction SilentlyContinue
    }
}
```

После обновления запусти `music` снова.

## HD-обложки в Windows Terminal

1. Установи Windows Terminal.

   ```powershell
   winget install --id Microsoft.WindowsTerminal --exact --source winget
   ```

2. Открой **Windows Terminal** через меню «Пуск» и выбери вкладку **PowerShell** внутри него.
3. Запусти `music`, если он в `PATH`, или `.\music.exe` из папки с файлом.
4. В плеере нажимай **G**, пока сверху не появится `g:hd`.

Windows Terminal поддерживает графику Sixel начиная с версии 1.22. Если плеер показывает `g:hd>pixel`, терминал не подтвердил графический режим HD. [Заметки к выпуску Windows Terminal 1.22](https://github.com/microsoft/terminal/discussions/18516)
