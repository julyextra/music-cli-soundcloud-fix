# music-cli для Windows

Это форк [noobsera13-hash/music-cli](https://github.com/noobsera13-hash/music-cli).

## Установка на Windows x64

1. Скачай [music.exe](https://github.com/julyextra/music-cli-soundcloud-fix/releases/latest/download/music.exe). На [странице релиза](https://github.com/julyextra/music-cli-soundcloud-fix/releases/latest) есть файл `SHA256SUMS` для проверки загрузки.
2. Открой PowerShell в папке с файлом и запусти плеер.

   ```powershell
   .\music.exe
   ```

Если папка с `music.exe` уже добавлена в `PATH`, запускай плеер командой `music` из любой папки.

## Активность в Discord

Во время воспроизведения Discord показывает трек, исполнителя и прогресс. Для поддерживаемых сервисов плеер добавляет значок сервиса и обложку, если у неё есть публичная ссылка. На паузе плеер снимает статус.

![Карточка SoundCloud в Discord с обложкой, исполнителем и прогрессом](assets/discord-activity.gif)

1. Создать приложение тут [Discord Developer Portal](https://discord.com/developers/applications).
2. Жмем **New Application** . В разделе **General Information** скопируем **Application ID**. Нужны только цифры. Токен бота и Client Secret не нужны.
3. В плеере нажмем **O** и находим раздел **Фоновое управление**. Выбераем **Discord Application ID**, нажмем **Enter**, вставляем ID и снова **Enter**.
4. Включаем **Discord Rich Presence**. Когда рядом с ID появится «подключено», включаем трек и проверяем профиль.

Если видишь «Discord отклонил ID», проверь, что скопировал ID приложения. Если подключение есть, но друзья не видят статус, проверь настройки видимости активности в Discord. Чтобы перестать передавать сведения о музыке, отключи **Discord Rich Presence** в плеере.

![Создание приложения Discord и ввод Application ID в настройках плеера](assets/guide.gif)

## Тема по обложке

Нажми **O** и включи **Тема по обложке**. Цвет выделения будет меняться вместе с обложкой трека. В режиме совместимости и для треков без обложки сохраняются стандартные цвета.

![Цвет выделения в плеере меняется вместе с обложкой трека](assets/theme.gif)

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
