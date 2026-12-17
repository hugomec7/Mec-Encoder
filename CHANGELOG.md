# Changelog · Novidades

## 0.3.16

**English**
- **TikTok downloads work again with your account.** Videos that need login (for example, age-restricted ones) failed with "HTTP Error 403: Forbidden" even after logging in. The cause was a single anti-bot cookie from TikTok that only works in the login window's browser; sent by the downloader, TikTok blocked everything. The app now sends your TikTok session without that cookie, and these videos download normally. The login you already saved keeps working.

**Português**
- **TikTok voltou a baixar com a sua conta.** Vídeos que pedem login (por exemplo, os restritos por idade) davam "HTTP Error 403: Forbidden" mesmo depois de entrar na conta. A causa era um único cookie anti-robô do TikTok que só vale no navegador da janela de login; enviado pelo baixador, o TikTok bloqueava tudo. Agora o app manda a sua sessão do TikTok sem esse cookie, e esses vídeos baixam normalmente. O login que você já fez continua valendo.

## 0.3.15

**English**
- **X videos download normally again (browser extension 1.4.1).** X changed how its pages are built and the button could no longer find the post of the video: on the timeline it sent `x.com/home` (and the app opened the "pick videos" window, minimized), and in a conversation it sent the main post even for a video in a reply. Now it finds the post of the video it is on, never sends the timeline, and X videos download normally again, on the timeline, in conversations and in replies. Installed extensions update by themselves.
- **Chrome and Edge.** The app now also tells Chrome, Edge and Chromium where `mec-link.exe` is, so the same extension works there (for now, load it in developer mode; the Edge Add-ons page is coming). It also recognizes the extension installed from the Edge store by itself.
- **Updating in two steps.** Clicking Update starts the download right away, with a progress bar in the top button, in the corner notice and in Settings. When it finishes, the button turns green: **Restart and install** closes the app, installs and opens the new version. If something is converting or downloading, it asks first.
- **Fixed:** the Firefox icon in News, Settings and the Download tab card could show only a purple circle.

**Português**
- **Vídeos do X voltaram a baixar normalmente (extensão do navegador 1.4.1).** O X mudou a forma como monta as páginas e o botão não achava mais o post do vídeo: na timeline ele mandava `x.com/home` (e o app abria a janela de escolher vídeos, minimizada), e numa conversa mandava o post principal mesmo para o vídeo de uma resposta. Agora ele acha o post do vídeo em que está, nunca manda a timeline, e os vídeos do X voltaram a baixar normalmente, na timeline, em conversas e em respostas. As extensões instaladas se atualizam sozinhas.
- **Chrome e Edge.** O app agora também avisa o Chrome, o Edge e o Chromium onde está o `mec-link.exe`, então a mesma extensão funciona neles (por enquanto, carregada no modo desenvolvedor; a página na loja do Edge vem em seguida). Ele também reconhece sozinho a extensão instalada pela loja do Edge.
- **Atualização em dois passos.** Clicar em Atualizar começa o download na hora, com uma barra no botão do topo, no aviso do canto e nas Configurações. Quando termina, o botão fica verde: **Reiniciar e instalar** fecha o app, instala e abre a versão nova. Se estiver convertendo ou baixando algo, ele pergunta antes.
- **Corrigido:** o ícone do Firefox nas Novidades, nas Configurações e no cartão da aba Baixar podia aparecer só como um círculo roxo.

## 0.3.14

**English**
- **Installing the Firefox extension is clear now.** The **Install extension** button is in three places: the News window (the whole highlight card installs), the Download tab card and Settings › Firefox extension, now with the Firefox icon and a line explaining what happens. Clicking opens the signed extension in Firefox (even if your default browser is another one), and Firefox asks to add it.
- **Fixed: "Connected" without the extension.** The app now reads Firefox's own list of extensions to know if Mec Encoder's extension is installed and enabled. It shows **Installed ✓** only when it really is, and updates by itself when you come back to the app after installing or removing it.
- Without Firefox on the computer, the button becomes **Get Firefox** (official Mozilla page).

**Português**
- **Instalar a extensão do Firefox ficou claro.** O botão **Instalar extensão** está em três lugares: na janela de Novidades (o card de destaque inteiro instala), no cartão da aba Baixar e em Configurações › Extensão do Firefox, agora com o ícone do Firefox e uma linha explicando o que acontece. O clique abre a extensão assinada no Firefox (mesmo que o seu navegador padrão seja outro), e o Firefox pergunta se pode adicionar.
- **Corrigido: "Conectada" sem a extensão.** O app agora lê a lista de extensões do próprio Firefox para saber se a extensão do Mec Encoder está instalada e ativa. Ele mostra **Instalada ✓** só quando está mesmo, e atualiza sozinho quando você volta para o app depois de instalar ou tirar a extensão.
- Sem Firefox no computador, o botão vira **Baixar o Firefox** (página oficial da Mozilla).

## 0.3.13

**English**
- **Firefox extension.** Download videos without leaving the browser. Copy the video link (on X: Share › Copy link) and click the Mec Encoder icon: a menu shows the link and the options **Quick download**, **Audio only**, **GIF** and **Choose quality…**. It also works by right-clicking a link, a video or the page. Install it from the Download tab (**Install extension**) or from Options.
- **Button on top of videos (optional).** In the extension menu › Advanced, turn on "Button on videos": a small round icon appears over any video on any site, with the same menu. Drag it to move it (the spot is saved per site), choose the default position (top or bottom; left, center or right) and list the sites where it shouldn't appear. Off by default; Firefox asks for permission to access all sites only when you turn it on.
- **Doesn't interrupt you.** Downloads sent from the browser go to the Download tab without bringing the window to the front. With the app closed, it opens minimized. The same link isn't downloaded twice.
- **How it connects.** The new `mec-link.exe` (in the `bin` folder) is the bridge between Firefox and the app (Firefox "native messaging"). The app sets it up by itself every time it opens. Nothing goes to the internet: the link goes from the browser to the app on your own computer.
- **News window**: shorter, only with the version you are using, and the main new feature highlighted. The full notes stay here on GitHub.
- Test versions now have "teste" in the name (for example `0.3.13-teste.1`) and are updated to the final version.

**Português**
- **Extensão para o Firefox.** Baixe vídeos sem sair do navegador. Copie o link do vídeo (no X: Compartilhar › Copiar link) e clique no ícone do Mec Encoder: um menu mostra o link e as opções **Baixar rápido**, **Só o áudio**, **GIF** e **Escolher qualidade…**. Também funciona com o botão direito num link, num vídeo ou na página. Instale pela aba Baixar (**Instalar extensão**) ou pelas Opções.
- **Botão em cima dos vídeos (opcional).** No menu da extensão › Avançado, ligue "Botão em cima dos vídeos": aparece um ícone redondo pequeno sobre qualquer vídeo de qualquer site, com o mesmo menu. Arraste para mudar o lugar (fica salvo por site), escolha a posição padrão (em cima ou embaixo; à esquerda, no centro ou à direita) e liste os sites onde ele não deve aparecer. Vem desligado; o Firefox pede a permissão de acessar todos os sites só quando você liga.
- **Não atrapalha.** Os downloads mandados pelo navegador vão para a aba Baixar sem trazer a janela para a frente. Com o app fechado, ele abre minimizado. O mesmo link não é baixado duas vezes.
- **Como conecta.** O novo `mec-link.exe` (na pasta `bin`) é a ponte entre o Firefox e o app ("native messaging" do Firefox). O app configura sozinho toda vez que abre. Nada vai para a internet: o link sai do navegador e vai para o app no seu próprio computador.
- **Janela de Novidades**: mais curta, só com a versão que você está usando e a novidade principal em destaque. As notas completas continuam aqui no GitHub.
- Versões de teste agora têm "teste" no nome (por exemplo `0.3.13-teste.1`) e recebem a atualização para a versão final.

## 0.3.12

**English**
- **Tasks folder: queue without converting.** A new optional field `"start": false` in the job `.json` puts the files in the app's queue with the chosen preset and leaves them waiting for you to click Convert. Nothing renders on its own. The options (`outputFolder`, `keepTree`, `suffix`, `subfolder`, `trim`, `join`, `deleteSource`) are kept in each item, and the items survive closing and opening the app. The job `.json` goes to `queued\` and `<name>.status.json` stays with `state: "queued"`. A preset that doesn't exist sends the job to `failed\` with `error: "preset-not-found"`. Jobs without `"start"` work as before. Details in `jobs\README.txt`.
- **Jobs placed while the app is closed** are picked up as soon as it opens, after the window is ready.
- **Open files from the command line**: `mec-encoder.exe "file" "folder"` adds them to the queue with the default preset, without converting. With the app already open, the paths go to the open window and it comes to the front.

**Português**
- **Pasta de tarefas: enfileirar sem converter.** Um campo novo e opcional, `"start": false`, no `.json` do pedido coloca os arquivos na fila do app com a predefinição pedida e deixa parados, esperando você clicar em Converter. Nada renderiza sozinho. As opções (`outputFolder`, `keepTree`, `suffix`, `subfolder`, `trim`, `join`, `deleteSource`) ficam guardadas em cada item, e os itens continuam na fila depois de fechar e abrir o app. O `.json` do pedido vai para `queued\` e o `<nome>.status.json` fica com `state: "queued"`. Predefinição que não existe manda o pedido para `failed\` com `error: "preset-not-found"`. Pedidos sem `"start"` funcionam como antes. Detalhes no `jobs\README.txt`.
- **Pedidos colocados com o app fechado** são pegos assim que ele abre, depois que a janela fica pronta.
- **Abrir arquivos pela linha de comando**: `mec-encoder.exe "arquivo" "pasta"` coloca na fila com a predefinição padrão, sem converter. Com o app já aberto, os caminhos vão para a janela aberta e ela vem para a frente.

## 0.3.11

**English**
- **Support for new sites in Download.** When a site isn't recognized, Mec Encoder now looks for the video on the page itself. With one video it downloads right away; with several, the list opens so you can choose.
- **Link list**: the recent folder shortcuts have an X on hover to remove them from the history (the folder on disk isn't touched).

**Português**
- **Suporte a novos sites no Baixar.** Quando o site não é reconhecido, o Mec Encoder agora procura o vídeo na própria página. Com um vídeo, baixa direto; com vários, abre a lista para você escolher.
- **Lista de links**: os atalhos de pastas recentes têm um X ao passar o mouse, para tirar do histórico (a pasta no disco não é mexida).

## 0.3.10

**English**
- **Link list: `{link}` and `{user}` fixed.** Reading a link didn't pass the video id, the @ and the date to the list, so `{link}` came out empty and the file was named after the link itself. On X, the @ and the post number now come from the link itself (`x.com/<user>/status/<number>`): `{user}_{link}` gives `@user_2121333733617701141`. Groups already saved are fixed when the list opens.
- **Rename with one click**, like in Completed: hover over the name and click. If the video is checked together with others, all checked videos are renamed at once.
- The selection bar keeps only "Select all" and "Copy links".
- The `{ }` button on an empty Model field now inserts only the tag you clicked.

**Português**
- **Lista de links: `{link}` e `{usuario}` corrigidos.** A leitura do link não passava o id do vídeo, o @ e a data para a lista, então o `{link}` saía vazio e o arquivo ficava com o próprio link como nome. No X, o @ e o número do post agora vêm do próprio link (`x.com/<usuario>/status/<número>`): `{usuario}_{link}` vira `@usuario_2121333733617701141`. Os grupos já salvos são corrigidos ao abrir a lista.
- **Renomear com um clique**, igual em Concluídos: passe o mouse no nome e clique. Se o vídeo estiver marcado junto com outros, todos os marcados são renomeados de uma vez.
- A barra dos selecionados ficou só com "Selecionar todos" e "Copiar links".
- O botão `{ }` com o campo Modelo vazio agora coloca só a etiqueta clicada.

## 0.3.9

**English**
- **Name model per group** in the Link list: each group has its own "Model" field (for example `{title}_{date}` for Memes and `{user}_{title}_{id}` for Motion). Empty uses the model from Options. The `{ }` button lists the tags, including `{group}`, and the X goes back to the model from Options.

**Português**
- **Modelo do nome por grupo** na Lista de links: cada grupo tem o próprio campo "Modelo" (por exemplo `{titulo}_{data}` para Memes e `{usuario}_{titulo}_{id}` para Motion). Vazio, usa o modelo das Opções. O botão `{ }` mostra as etiquetas, inclusive `{grupo}`, e o X volta para o modelo das Opções.

## 0.3.8

**English**
- **Advanced link list** in Download:
  - **Groups** in tabs (for example Memes and Motion), each with its own folder, subfolder, prefix/suffix (`{group}` becomes the group name) and download options. Groups are kept until you click the X on the tab. "Download this group" or "Download all".
  - **Rename like in File Pilot**: select one or several videos (checkbox, click, Ctrl/Shift+click) and press F2 or double-click the name. Each name gets its own cursor, and typing, arrows, Ctrl+arrows (words), Shift (select), Home/End, delete, paste and Ctrl+Z apply to all of them at once.
  - Copy the link of one video or of all selected ones, a subfolder only for the selected ones, and X removes every selected video (Ctrl+Shift+Z brings them back).
  - **Duplicate warning**: the same video pasted twice (even as twitter.com and x.com, or with `?s=20`) is marked, with "Remove duplicates".
- **File name model** (Download → Options): `{user}_{title}_{id}` by default, with `{site}`, `{date}` and `{quality}`. It applies to every download, including Quick download. An empty tag disappears along with its separator.

**Português**
- **Lista de links avançada** no Baixar:
  - **Grupos** em abas (por exemplo Memes e Motion), cada um com pasta, subpasta, prefixo/sufixo (`{grupo}` vira o nome do grupo) e as opções de baixar. Os grupos ficam guardados até você clicar no X da aba. "Baixar este grupo" ou "Baixar todos".
  - **Renomear como no File Pilot**: selecione um ou vários vídeos (caixinha, clique, Ctrl/Shift+clique) e aperte F2 ou dê clique duplo no nome. Cada nome ganha a sua agulha, e digitar, setas, Ctrl+setas (palavras), Shift (selecionar), Home/End, apagar, colar e Ctrl+Z valem para todos ao mesmo tempo.
  - Copiar o link de um vídeo ou de todos os selecionados, subpasta só para os selecionados, e o X tira todos os selecionados (Ctrl+Shift+Z traz de volta).
  - **Aviso de repetidos**: o mesmo vídeo colado duas vezes (mesmo como twitter.com e x.com, ou com `?s=20`) fica marcado, com "Remover repetidos".
- **Modelo do nome do arquivo** (Baixar → Opções): `{usuario}_{titulo}_{id}` por padrão, com `{site}`, `{data}` e `{qualidade}`. Vale em todo download, inclusive o Baixar rápido. Etiqueta vazia some junto com o separador.

## 0.3.7

**English**
- **Fix: "Delete original" works again.** Since 0.3.4 the new player kept the video open for the preview, and Windows doesn't move an open file to the Recycle Bin, so the original stayed in place without any warning. Now the preview lets go of the file before deleting, it tries again for a few seconds if another program is holding it, and if it still can't, a message says so (the new file is always saved).

**Português**
- **Correção: "Apagar o original" voltou a funcionar.** Desde a 0.3.4 o player novo deixava o vídeo aberto para a prévia, e o Windows não manda para a Lixeira um arquivo aberto, então o original ficava no lugar sem nenhum aviso. Agora a prévia solta o arquivo antes de apagar, tenta de novo por alguns segundos se outro programa estiver segurando, e se mesmo assim não der, aparece um aviso (o arquivo novo é sempre salvo).

## 0.3.6

**English**
- **Link list** in Download: paste several links at once and each video shows up with its name, thumbnail, site and length before downloading (a playlist or profile becomes one row per video; links with an error are left out). Choose a folder just for this list, for example Memes, without changing the usual download folder; folders you used before stay as shortcuts. The same options as "Download…": Video (max quality, 1080, 720 or 480, web ready), Audio, GIF or Thumbnail, plus subtitles and thumbnail. Each download in the list shows the folder it goes to.
- **Fix**: in Convert, the aspect ratio mode showed "Crop" instead of its usual name since 0.3.5.

**Português**
- **Lista de links** no Baixar: cole vários links de uma vez e cada vídeo aparece com nome, miniatura, site e duração antes de baixar (playlist ou perfil vira uma linha por vídeo; link com erro fica de fora). Escolha uma pasta só para essa lista, por exemplo Memes, sem mudar a pasta de sempre do Baixar; as pastas usadas antes ficam como atalho. As mesmas opções do "Baixar...": Vídeo (qualidade máxima, 1080, 720 ou 480, pronto para web), Áudio, GIF ou Miniatura, além de legenda e miniatura junto. Cada download da lista mostra a pasta para onde vai.
- **Correção**: no Converter, o modo de proporção mostrava "Crop" no lugar de "Cortar" desde a 0.3.5.

## 0.3.5

**English**
- **Crop in the Cutter**, like Premiere's Crop: press **C** (or the Crop button) and drag the box to keep only part of the picture, for example just the video of a meme, without the black bars and the text. 8 handles, drag inside to move, drag outside to draw a new box; ratio Free, Original, 9:16, 16:9, 1:1 or 4:5; or type how many pixels to remove from each side. The video comes out at the crop size, in Export and in Convert, and the preview and play already show the result.
- **Export saves right in the Cutter**: it no longer goes through the Convert queue nor shows a preset. The video stays exactly like the original, only without the parts you cut (and cropped, if you cropped). Progress shows in the button itself (click to cancel), and when it finishes you can play it or show it in the folder.
- **"Go to Convert"** replaces the "Convert" button in the Cutter, so it doesn't look like it converts right away.
- **Download as GIF**: new GIF button next to Audio (and a GIF option in "Download…", with a part of the video if you want). It downloads only the picture and delivers a .gif with the settings of the GIF preset from Convert. The "GIF" on X, which is actually a video, now comes as a real GIF. Videos you already downloaded have a GIF button in their row.

**Português**
- **Crop no Cortador**, como o Corte do Premiere: aperte **C** (ou o botão Crop) e arraste o retângulo para ficar só com uma parte da imagem, por exemplo só o vídeo de um meme, sem as bordas pretas e o texto. 8 alças, arrastar dentro move, arrastar fora desenha um novo; proporção Livre, Original, 9:16, 16:9, 1:1 ou 4:5; ou digite quantos pixels tirar de cada lado. O vídeo sai no tamanho do recorte, no Exportar e no Converter, e a prévia e o play já mostram o resultado.
- **Exportar salva ali mesmo no Cortador**: não passa mais pela fila do Converter nem mostra preset. O vídeo fica exatamente como o original, só sem os trechos que você cortou (e recortado, se usou o crop). O andamento aparece no próprio botão (clique para cancelar) e no fim dá para tocar ou mostrar na pasta.
- **"Ir para o Conversor"** no lugar do botão "Converter" do Cortador, para não parecer que converte na hora.
- **Baixar como GIF**: botão GIF novo ao lado de Áudio (e opção GIF em "Baixar...", com trecho se quiser). Baixa só a imagem e entrega um .gif com o ajuste do preset GIF do Converter. O "GIF" do X, que na verdade é vídeo, agora vem como GIF de verdade. Os vídeos já baixados têm um botão GIF na linha.

## 0.3.4

**English**
- **New player, like a video editor**: clicking or dragging on the timeline, the arrow keys and play no longer open FFmpeg each time. A player engine keeps the video open, reads it on the graphics card (GPU) when it can, and keeps the frames around the playhead ready in memory, so nearby frames show instantly. Works in the Cutter and in Convert (both sides of Compare).
- **Play through the engine**: picture and sound together, already without the cut parts and with no stutter between cuts; speed keeps the pitch of the voice. **J** plays backward (again: 2×, 4×), **L** forward (2×, 4×), **K** pauses. If the engine fails on a file, the old player takes over.
- **Preview quality like Premiere**: menu next to the speed with Paused and Playing, each in Automatic, Full, 1/2, 1/4 or 1/8.
- **Frame memory** in Settings (1 to 8 GB of RAM) and an option to show the player timings on the video.
- **Exact frame on cuts**: Export and GIF parts now start on the exact frame even right before a keyframe (in some HEVC videos the cut could start 1–3 frames late). The preview also shows the right frame there.
- **Download**: finished downloads keep the link: **Copy link** or **Download again** (choose quality, video or audio only).

**Português**
- **Player novo, como de editor de vídeo**: clicar ou arrastar na linha do tempo, as setas e o play não abrem mais o FFmpeg a cada vez. Um motor de reprodução fica com o vídeo aberto, lê na placa de vídeo quando dá e guarda na memória os quadros em volta da agulha, então os quadros perto aparecem na hora. Vale no Cortador e no Converter (os dois lados do Comparar).
- **Play pelo motor**: imagem e som juntos, já sem os trechos cortados e sem engasgo entre os cortes; a velocidade mantém o tom da voz. **J** toca para trás (de novo: 2×, 4×), **L** para frente (2×, 4×), **K** pausa. Se o motor falhar num arquivo, o player antigo assume.
- **Qualidade do preview como no Premiere**: menu ao lado da velocidade com Pausado e Tocando, cada um em Automática, Completa, 1/2, 1/4 ou 1/8.
- **Memória de quadros** nas Configurações (1 a 8 GB de RAM) e opção de mostrar os tempos do player no vídeo.
- **Quadro exato nos cortes**: Exportar e os trechos do GIF agora começam no quadro exato mesmo logo antes de um quadro-chave (em alguns vídeos HEVC o corte podia começar 1 a 3 quadros depois). A prévia também mostra o quadro certo ali.
- **Baixar**: os downloads concluídos guardam o link: **Copiar link** ou **Baixar de novo** (escolher qualidade, vídeo ou só áudio).

## 0.3.3

**English**
- **Video to GIF** in Convert: a new GIF preset (in the GIF folder) with width, fps, quality (High or Light), loop, aspect ratio and rotation. With cuts, only the cuts become a GIF; joined, they make a single GIF. HDR videos are converted to normal colors.
- **Export in the Cutter now only cuts**: the video keeps everything from the original (codec, resolution, fps, bitrate, bit depth, chroma, file format and audio), with no HDR conversion, scaling or rotation, cut on the exact frame. It is saved next to the original as Video_corte.mp4 (several separate cuts: _corte_01, _corte_02…). The video's preset doesn't change; in the queue it shows as "Cut only".
- **Convert** replaces Finish in the Cutter: it keeps the cuts and opens the Convert tab with the video selected, to choose the preset and render as you like.
- **Play in the Cutter** with screen recordings and other files the player can't jump into: it used to play from the start (as if the cut were at the beginning, and "Skipping cuts" seemed to do nothing). Now it switches to the live preview and starts on the right frame.

**Português**
- **Vídeo para GIF** no Converter: preset novo de GIF (na pasta GIF) com largura, FPS, qualidade (Alta ou Leve), repetir, proporção e giro. Com cortes, só os trechos viram GIF; juntos, saem num GIF só. Vídeo HDR sai com as cores normais.
- **Exportar no Cortador agora só corta**: o vídeo mantém tudo do original (codec, resolução, fps, bitrate, profundidade, croma, formato do arquivo e áudio), sem converter HDR, mudar o tamanho ou girar, cortado no quadro exato. Salva ao lado do original como Vídeo_corte.mp4 (vários cortes separados: _corte_01, _corte_02…). O preset do vídeo não muda; na fila aparece como "Só corte".
- **Converter** substitui o Concluir no Cortador: guarda os cortes e abre a aba Converter com o vídeo selecionado, para escolher o preset e renderizar como quiser.
- **Play no Cortador** com gravação de tela e outros arquivos em que o player não consegue pular para o meio: tocava do começo (como se o corte estivesse no início, e o "Pulando cortes" parecia não fazer nada). Agora passa para a prévia ao vivo e começa no quadro certo.

## 0.3.2

**English**
- **Three tabs at the top: Convert · Cut · Download** (Ctrl+1, Ctrl+2, Ctrl+3). Note: Download moved from Ctrl+2 to Ctrl+3.
- **Cut tab**: opens the Cutter on the selected video. With no video, drag one there or click **Open video…** and it goes straight into the Cutter.
- **Export in the Cutter**: finishes and starts rendering that video with the cuts right away. **Finish** still just keeps the cuts and goes back to the queue.
- **Cleaner Download tab**: only **Quick download** (Ctrl+V, best quality), **Audio** (Ctrl+Shift+V, just the sound), **Download…** and **Save to**. Ready for web, audio format and Accounts moved to **Options**.
- **Download…** opens with the link from Ctrl+C in a field at the top. Paste several links there, one per line, to pick which ones to download. **Ready for web** is also in this window, in sync with Options.
- **Downloading and Done tabs** in the list: finished downloads move to Done by themselves.
- In Done: **▶ on the thumbnail** plays the video, and the new **✂ Cut** button sends a downloaded video straight to the Cutter. Download, cut and export without leaving the app.

**Português**
- **Três abas no topo: Converter · Cortar · Baixar** (Ctrl+1, Ctrl+2, Ctrl+3). Atenção: Baixar passou do Ctrl+2 para o Ctrl+3.
- **Aba Cortar**: abre o Cortador no vídeo selecionado. Sem vídeo, arraste um para lá ou clique em **Abrir vídeo…**, e ele entra direto no Cortador.
- **Exportar no Cortador**: conclui e já começa a renderizar o vídeo com os cortes. **Concluir** continua só guardando os cortes e voltando para a fila.
- **Aba Baixar mais enxuta**: só **Baixar rápido** (Ctrl+V, maior qualidade), **Áudio** (Ctrl+Shift+V, só o som), **Baixar…** e **Salvar em**. Pronto para web, formato do áudio e Contas foram para **Opções**.
- **Baixar…** abre com o link do Ctrl+C num campo no topo. Cole vários links ali, um por linha, para escolher quais baixar. O **Pronto para web** também está nessa janela, junto com o das Opções.
- **Abas Baixando e Concluídos** na lista: o que termina passa sozinho para Concluídos.
- Em Concluídos: o **▶ na miniatura** assiste ao vídeo, e o novo botão **✂ Cortar** manda o vídeo baixado direto para o Cortador. Baixe, corte e exporte sem sair do app.

## 0.3.1

**English**
- **Accounts** in the Download tab: Instagram, YouTube, X, Facebook and TikTok. **Sign in** opens the site's own login page in a private window; as soon as you are in, the app saves the session and closes the window. The session stays only on this PC and is used by every download from that site. **Sign out** deletes it.
  - A download that needs a login shows **Sign in to Instagram** (or the site) right on the row; after you sign in, it starts again by itself.
- **Quality** in the tab options: Best, 1080p, 720p or 480p, used by the quick buttons and the several-links box. 1080p counts the shorter side, so a vertical 1080×1920 video is 1080p.
- **Choose quality…** (under the quick buttons): reads the link in Ctrl+C and shows each resolution with fps and estimated size, plus **Audio only** and **Thumbnail only**.
  - **Subtitles** (pick the language, including YouTube's automatic one) and the **thumbnail** can come together, saved next to the video with the same name (Video.pt.srt, Video.jpg).
  - **Only a section** (from 1:20 to 1:45): downloads just that piece, cut on the exact frame. The file name carries the section.
- **Playlists, channels and profiles**: the link opens a list to tick which videos to download, as video or audio and in the chosen quality. The quick buttons open this list too, instead of downloading hundreds of videos at once.

**Português**
- **Contas** na aba Baixar: Instagram, YouTube, X, Facebook e TikTok. **Entrar** abre a página de login do próprio site numa janela anônima; assim que você entra, o app guarda a sessão e fecha a janela. A sessão fica só neste PC e vale para todos os downloads daquele site. **Sair** apaga a sessão.
  - Um download que precisa de login mostra **Entrar no Instagram** (ou no site) na própria linha; depois de entrar, ele recomeça sozinho.
- **Qualidade** nas opções da aba: Máxima, 1080p, 720p ou 480p, usada pelos botões rápidos e pela caixa de vários links. O 1080p conta pelo lado menor, então um vídeo em pé 1080×1920 é 1080p.
- **Escolher qualidade…** (embaixo dos botões rápidos): lê o link do Ctrl+C e mostra cada resolução com fps e tamanho estimado, além de **Só áudio** e **Só a miniatura**.
  - **Legenda** (com o idioma, inclusive a automática do YouTube) e **miniatura** podem vir junto, salvas ao lado do vídeo com o mesmo nome (Vídeo.pt.srt, Vídeo.jpg).
  - **Só um trecho** (de 1:20 até 1:45): baixa só esse pedaço, cortado no quadro exato. O nome do arquivo leva o trecho.
- **Playlists, canais e perfis**: o link abre uma lista para marcar quais vídeos baixar, em vídeo ou áudio e na qualidade escolhida. Os botões rápidos também abrem essa lista, em vez de baixar centenas de vídeos de uma vez.

## 0.3.0

**English**
- **New Download tab** (Ctrl+2): copy a video link from YouTube, TikTok, X, Facebook, Reddit and hundreds of other sites, and click **Download video** or **Download audio**. It downloads right away in the best quality, without asking anything. Shortcuts in the tab: **Ctrl+V** (video) and **Ctrl+Shift+V** (audio). The link in Ctrl+C shows under the buttons.
  - **Several links at once**: paste one per line. Up to 3 downloads at the same time.
  - **Ready for web** (on by default): the video comes out as H.264 + AAC in .mp4, which opens in WhatsApp, Instagram and the browser. If the site already sent it that way, it only reorganizes the file; if not (VP9, AV1, HEVC, Opus), it converts on the graphics card in seconds. Turn it off to keep the file exactly as the site sent it.
  - **Audio saved as** WAV, M4A, MP3 or FLAC, chosen once.
  - **Save to**: Downloads\Mec Encoder by default, with the full path shown. Click it to open the folder.
  - Done downloads: **▶ plays in the Windows player** (or double-click the row), click the **name to rename** the file, send it to the converter queue or show it in the folder.
  - First time only, the app downloads yt-dlp and Deno (about 60 MB). yt-dlp updates itself once a day; if a site changes, it updates and tries again.
  - Not yet: Instagram and age-restricted videos need a login, which comes in a next version. Netflix, Spotify and other DRM-protected services can't be downloaded.
- **8 new languages**: Spanish, French, German, Italian, Russian, Japanese, Korean and Simplified Chinese. The first time, the app opens in the Windows language.
- **Studio is the default theme** for new installs (your current theme stays).
- **New versions show up by themselves**: the app checks when it opens, every 3 hours and when you come back to it, and shows a notice in the corner. Option in Settings › Updates.
- **Settings reorganized**: shortcuts have their own page (Edit button), GPU is under Performance, Playback comes before the folders.
- **Saved previews unused for 7 days are deleted** by themselves (option: 1, 7, 30 days or never).
- **Fix**: a single cut no longer stutters at the start in MPC, nor plays the audio out of sync in Films & TV and Windows Media Player. The audio is now rewritten in the same format as the original, starting together with the video.
- **Fix**: "Delete the original" now also works for cut videos (it goes to the Recycle Bin after all cuts are done and checked).
- **Fix**: the icon of the selected item in menus no longer disappears on the blue highlight.

**Português**
- **Nova aba Baixar** (Ctrl+2): copie o link de um vídeo do YouTube, TikTok, X, Facebook, Reddit e centenas de outros sites e clique em **Baixar vídeo** ou **Baixar áudio**. Baixa na hora, na maior qualidade, sem perguntar nada. Atalhos na aba: **Ctrl+V** (vídeo) e **Ctrl+Shift+V** (áudio). O link que está no Ctrl+C aparece embaixo dos botões.
  - **Vários links de uma vez**: cole um por linha. Até 3 downloads ao mesmo tempo.
  - **Pronto para web** (ligado por padrão): o vídeo sai em H.264 + AAC em .mp4, que abre no WhatsApp, Instagram e navegador. Se o site já mandou assim, só reorganiza o arquivo; se não (VP9, AV1, HEVC, Opus), converte na placa de vídeo em segundos. Desligado, guarda o arquivo exatamente como o site mandou.
  - **Áudio sai em** WAV, M4A, MP3 ou FLAC, escolhido uma vez.
  - **Salvar em**: Downloads\Mec Encoder por padrão, com o caminho completo à vista. Clique nele para abrir a pasta.
  - Downloads prontos: **▶ assiste no player do Windows** (ou dois cliques na linha), clique no **nome para renomear** o arquivo, mande para a fila do conversor ou mostre na pasta.
  - Só na primeira vez, o app baixa o yt-dlp e o Deno (cerca de 60 MB). O yt-dlp se atualiza sozinho uma vez por dia; se um site mudar, ele atualiza e tenta de novo.
  - Ainda não: Instagram e vídeos com restrição de idade pedem login, que chega numa próxima versão. Netflix, Spotify e outros serviços com DRM não podem ser baixados.
- **8 idiomas novos**: espanhol, francês, alemão, italiano, russo, japonês, coreano e chinês simplificado. Na primeira vez, o app abre no idioma do Windows.
- **Estúdio é o tema padrão** para quem instala agora (quem já usa continua com o seu).
- **Versões novas aparecem sozinhas**: o app procura ao abrir, a cada 3 horas e ao voltar para ele, e mostra um aviso no canto. Opção em Configurações › Atualizações.
- **Configurações reorganizadas**: atalhos numa página própria (botão Editar), GPU em Desempenho, Reprodução antes das pastas.
- **Prévias guardadas sem uso há 7 dias são apagadas** sozinhas (opção: 1, 7, 30 dias ou nunca).
- **Correção**: um corte só não trava mais no começo no MPC, nem toca o áudio fora de sincronia no Filmes e TV e no Reprodutor Multimídia. O áudio agora é regravado no mesmo formato do original, começando junto com o vídeo.
- **Correção**: "Apagar o original" também vale para vídeos cortados (vai para a Lixeira depois que todos os cortes saem e são conferidos).
- **Correção**: o ícone do item marcado nos menus não some mais sobre o azul.

## 0.2.11

**English**
- **Everything from the test versions 0.2.7 to 0.2.10** comes in this update: several cuts per video, the Cutter, timeline zoom, play with sound (plays the result, skipping the cuts), timecode ruler, magnet and configurable shortcuts. See them in What's new.
- **Skip cuts** has its own icon (a jump between two pieces) instead of scissors, turns blue when on and shows two texts: **Skipping cuts** (plays the result) and **Whole video** (plays the original). In the Cutter it is the same size as **New cut**.
- **Quieter play button**: a rounded square with a soft background, like the other controls, instead of the white circle. Simpler play and pause icons.
- **Even spacing** in the Cutter: In, ‹, ⏮, ▶, ⏭, › and Out are the same distance apart, away from the timecode.

**Português**
- **Tudo das versões de teste 0.2.7 a 0.2.10** vem nesta atualização: vários cortes por vídeo, o Cortador, zoom na linha do tempo, play com som (toca o resultado, pulando os cortes), régua de timecode, ímã e atalhos configuráveis. Veja em Novidades.
- **Pular cortes** ganhou ícone próprio (um salto entre dois pedaços) no lugar da tesoura, fica azul quando ligado e mostra dois textos: **Pulando cortes** (toca o resultado) e **Vídeo inteiro** (toca o original). No Cortador tem o mesmo tamanho do **Novo corte**.
- **Play mais discreto**: quadrado arredondado com fundo suave, como os outros controles, no lugar do círculo branco. Ícones de play e pause mais simples.
- **Espaçamento igual** no Cortador: Início, ‹, ⏮, ▶, ⏭, › e Fim com a mesma distância entre si, afastados do timecode.

## 0.2.10 (pré-lançamento)

**English**
- **Test version**: not offered by the app's automatic update. Download it from this page.
- **Play shows the result**: with cuts marked, play starts at the playhead and skips what was cut. Put the playhead near the end of a cut and press play to see how it joins the next one. The time on top of the preview shows where you are in the final file. The **Skip cuts** button (or **Shift+Space**) switches between playing with the cuts and playing the original; while playing, it continues from the same point.
- **⏮ ⏭ go from cut to cut** (start and last frame of each cut; without cuts, the beginning and the end). Shortcuts **↑ ↓**. They replace the 5-second buttons (Shift+← → still jump 5 seconds).
- **Volume slider** next to the speaker (click the speaker to mute).
- The **▶ Cuts** button was removed: the normal play does that now.
- The **In** and **Out** buttons show only their icons again.
- **Fix**: removing a cut with × now updates the list right away (before, it only disappeared from the timeline).

**Português**
- **Versão de teste**: a atualização automática do app não oferece esta versão. Baixe por esta página.
- **O play mostra o resultado**: com cortes marcados, o play começa na agulha e pula o que foi cortado. Ponha a agulha perto do fim de um corte e aperte play para ver como ele emenda no próximo. O tempo em cima da prévia mostra onde você está no arquivo final. O botão **Pular cortes** (ou **Shift+Espaço**) alterna entre tocar com os cortes e tocar o original; tocando, continua do mesmo ponto.
- **⏮ ⏭ vão de corte em corte** (início e último quadro de cada corte; sem cortes, o começo e o fim). Atalhos **↑ ↓**. Eles substituem os botões de 5 segundos (Shift+← → continuam pulando 5 segundos).
- **Controle de volume** deslizante ao lado do alto-falante (clicar no alto-falante tira o som).
- O botão **▶ Trechos** saiu: o play normal já faz isso.
- Os botões de **Início** e **Fim** voltaram a ser só o ícone.
- No app em português, **trecho** virou **corte**: "Novo corte", a lista de "Cortes" etc.
- **Correção**: tirar um corte pelo × atualiza a lista na hora (antes só sumia da linha do tempo).

## 0.2.9 (pré-lançamento)

**English**
- **Test version**: not offered by the app's automatic update. Download it from this page.
- **Play button** in the converter and in the Cutter, with sound. **Space** plays and pauses; **J K L** like Premiere (L again: 2×, 4×; K pauses; J goes back 1 second). Pausing snaps the playhead to the frame and shows the exact image of the original.
  - Phone videos play right away. Files the player can't open (Sony FX30 10-bit 4:2:2, HDR, ProRes…) are converted while they play, on the graphics card (NVIDIA, AMD or Intel) or on the CPU, starting in about a second.
  - **Auto** quality starts at 720p and lowers itself if the PC can't keep up. If not even 360p keeps up, a light preview is prepared once and plays right away the next time.
- **Play one cut**: hover over the cut number (1, 2, 3…) in the Cutter list and click ▶. It plays from the first to the last frame of the cut and stops there, with the time played and the cut's duration on top of the preview.
- **▶ Cuts** (**Shift+Space**) plays only the cuts, one after the other, like the joined file.
- **Repeat**, **speed** (0.25× to 4×), **volume** and an **audio meter** next to the timecode.
- **Timecode ruler** above the timeline: the numbers follow the zoom (minutes, seconds, frames). Click or drag on it to move the playhead.
- **Magnet**: dragging the playhead near the start or the end of a cut snaps it to the first or last frame. Hold **Alt** to drag without the magnet.
- New shortcuts (all can be changed in Settings › Shortcuts): **Shift+I / Shift+O** go to the start or the last frame of the cut, **Home / End** go to the beginning or the end, **Ctrl+L** turns Repeat on and off.
- Settings › **Playback**: preview quality, space for saved previews and **Delete** previews.

**Português**
- **Versão de teste**: a atualização automática do app não oferece esta versão. Baixe por esta página.
- **Botão de play** no conversor e no Cortador, com som. **Espaço** toca e pausa; **J K L** como no Premiere (L de novo: 2×, 4×; K pausa; J volta 1 segundo). Ao pausar, a agulha prende no quadro e volta a imagem exata do original.
  - Vídeos de celular tocam na hora. Arquivos que o player não abre (Sony FX30 10-bit 4:2:2, HDR, ProRes…) são convertidos enquanto tocam, na placa de vídeo (NVIDIA, AMD ou Intel) ou na CPU, começando em cerca de 1 segundo.
  - A qualidade **Auto** começa em 720p e baixa sozinha se o PC não acompanhar. Se nem 360p acompanhar, uma prévia leve é preparada uma vez e da próxima vez toca na hora.
- **Tocar um trecho**: passe o mouse no número do trecho (1, 2, 3…) na lista do Cortador e clique no ▶. Ele toca do primeiro ao último quadro do trecho e para ali, com o tempo tocado e a duração do trecho em cima da prévia.
- **▶ Trechos** (**Shift+Espaço**) toca só os trechos, um atrás do outro, como o arquivo juntado.
- **Repetir**, **velocidade** (0,25× a 4×), **volume** e **medidor de áudio** ao lado do timecode.
- **Régua de timecode** em cima da linha do tempo: os números acompanham o zoom (minutos, segundos, quadros). Clique ou arraste nela para mover a agulha.
- **Ímã**: arrastando a agulha perto do início ou do fim de um trecho, ela gruda no primeiro ou no último quadro. Segure **Alt** para arrastar sem ímã.
- Atalhos novos (todos dá para trocar em Configurações › Atalhos): **Shift+I / Shift+O** vão ao início ou ao último quadro do trecho, **Home / End** vão ao começo ou ao fim, **Ctrl+L** liga e desliga o Repetir.
- Configurações › **Reprodução**: qualidade da prévia, espaço para as prévias guardadas e **Apagar** prévias.

## 0.2.8 (pré-lançamento)

**English**
- **Test version**: not offered by the app's automatic update. Download it from this page.
- **Cutter**: cutting now has its own page, with a large preview and timeline and the list of cuts. Open it with the **Cut** button under the preview, the scissors on a queued video, right-click › Open the Cutter, or the **C** key. **Done** (Enter/Esc) goes back to the queue; **Cancel** undoes the changes.
  - **I** = start of the cut, **O** = end of the cut (the playhead frame is included), **S** = new cut at the playhead (inside a cut, it splits it).
  - The list shows each cut with start and end in timecode (you can type them), duration and ×. Clicking a cut takes the playhead to its start.
  - **[Separate | Joined]** above the list, and the names of the files that will be saved.
  - Click the edge of a cut to go to its first or last frame; drag to adjust frame by frame.
- **Playhead snaps to frames**, and the timecode counts frames like Premiere.
- **New zoom bar** under the timeline with the cuts in miniature: drag the middle to move, drag the ends to zoom.
- **Shortcuts** can be changed in Settings › Shortcuts.
- **Fixes**: dragging the zoomed preview stopped when the button was released (it kept following the mouse); the middle mouse button also moves the preview and the timeline.

**Português**
- **Versão de teste**: a atualização automática do app não oferece esta versão. Baixe por esta página.
- **Cortador**: cortar agora tem uma página própria, com prévia e linha do tempo grandes e a lista de trechos. Abra pelo botão **Cortar** embaixo da prévia, pela tesoura no vídeo da fila, pelo botão direito › Abrir o Cortador ou pela tecla **C**. **Concluir** (Enter/Esc) volta para a fila; **Cancelar** desfaz o que mudou.
  - **I** = início do trecho, **O** = fim do trecho (o quadro da agulha entra), **S** = trecho novo na agulha (dentro de um trecho, divide em dois).
  - A lista mostra cada trecho com início e fim em timecode (dá para digitar), duração e ×. Clicar num trecho leva a agulha ao começo dele.
  - **[Separados | Juntos]** em cima da lista, e os nomes dos arquivos que vão sair.
  - Clicar na borda de um trecho leva a agulha ao primeiro ou ao último quadro; arrastar ajusta quadro a quadro.
- **Agulha presa nos quadros**, e o timecode conta quadros como o Premiere.
- **Barra de zoom nova** embaixo da linha do tempo, com os trechos em miniatura: arraste o meio para andar, as pontas para dar zoom.
- **Atalhos** configuráveis em Configurações › Atalhos.
- **Correções**: arrastar a prévia com zoom para quando o botão é solto (antes continuava seguindo o mouse); o botão do meio do mouse também arrasta a prévia e a linha do tempo.

## 0.2.7 (pré-lançamento)

**English**
- **Test version**: not offered by the app's automatic update yet. Download it from this page if you want to try it.
- **Several cuts in the same video**: Ctrl+K (or the scissors button) starts a new cut at the playhead (inside a cut, it splits it in two); I and O move the start and end of the selected cut; drag the edges to adjust. Under the preview, the cuts menu chooses **one file per cut** (_01, _02...) or **join the cuts into one file**, and removes cuts. Joined cuts keep PCM audio from cameras like the FX30 and the camera timecode of the first cut.
- **Timeline zoom**: mouse wheel over the timeline zooms where the mouse is; Shift+wheel (or the small bar under it) moves sideways; = and - zoom on the playhead; \ shows everything. Up close each frame shows as a stripe, for frame-exact cuts.
- **Preview zoom**: mouse wheel over the video zooms in (sharper preview); drag to move; double-click to go back. In Compare, both sides move together.
- **The cut is yellow**: the marked part of the timeline is yellow, exactly what will be rendered. The blue area up to the playhead is gone.
- **Studio theme** (Settings › Appearance): graphite, quieter colors, technical numbers in a monospaced font. The other themes did not change.
- **Fixes**: image preview and thumbnail (JPG came out empty); a preset's color now changes right away, also while editing the preset.
- Command line: `--trim` can be repeated for several cuts, and `--join` joins them. Jobs folder: `"trim"` accepts a list of cuts and `"join": true`.

**Português**
- **Versão de teste**: a atualização automática do app ainda não oferece esta versão. Baixe por esta página se quiser testar.
- **Vários cortes no mesmo vídeo**: Ctrl+K (ou o botão da tesoura) começa um trecho novo na agulha (dentro de um trecho, divide em dois); I e O mudam o início e o fim do trecho escolhido; arraste as bordas para ajustar. Embaixo da prévia, o menu dos trechos escolhe **um arquivo por trecho** (_01, _02...) ou **juntar os trechos num arquivo**, e tira trechos. Trechos juntos mantêm o áudio PCM de câmeras como a FX30 e o timecode do primeiro trecho.
- **Zoom na linha do tempo**: rodinha do mouse em cima da linha do tempo dá zoom onde o mouse está; Shift+rodinha (ou a barrinha embaixo) anda para os lados; = e - dão zoom na agulha; \ mostra tudo. De perto cada quadro aparece como uma faixa, para cortar no quadro exato.
- **Zoom na prévia**: rodinha em cima do vídeo aproxima (a prévia vem mais nítida); arraste para andar; duplo clique volta. No Comparar, os dois lados andam juntos.
- **Trecho em amarelo**: a parte marcada da linha do tempo fica amarela, exatamente o que vai ser renderizado. Saiu a faixa azul até a agulha.
- **Tema Estúdio** (Configurações › Aparência): grafite, cores mais calmas, números técnicos em fonte mono. Os outros temas não mudaram.
- **Correções**: prévia e miniatura de imagem (JPG saía vazio); a cor do preset muda na hora, também editando o preset.
- Linha de comando: `--trim` pode repetir para vários trechos, e `--join` junta. Pasta de tarefas: `"trim"` aceita uma lista de trechos e `"join": true`.

## 0.2.6

**English**
- **Watch folders** (Settings): pick a folder and a preset; new files that land there are converted by themselves. It waits for the copy to finish, looks only at the folder itself (not subfolders), and files that were already there are left alone. Files that arrive while the app is closed are converted when it opens. Each folder can be turned on/off.
- **Jobs folder (automation)**: with Mec Encoder open, drop a .json with the files and the preset into the jobs folder (Settings › Automation › Open) and it goes into the queue and renders by itself. Progress goes to `<name>.status.json` (state, progress, output and error of each file). Output folder, suffix, subfolder and trim can be set in the job. Format in jobs\README.txt.
- **Command line: mec.exe** (in the app's bin folder): `mec convert <files or folders> --preset RAW`, with `--out`, `--suffix`, `--trim`, `--parallel`, `--dry-run` and `--json` (one line per event). Also `mec presets`, `mec probe` and `mec engine`. Same presets and same engine as the app. Settings › Automation › Copy path.
- The render engine now lives in the core, shared by the app and mec.exe.

**Português**
- **Pastas vigiadas** (Configurações): escolha uma pasta e um preset; arquivo novo que cair lá é convertido sozinho. Espera a cópia terminar, olha só a própria pasta (sem as subpastas) e o que já estava lá fica como está. Arquivos que chegarem com o app fechado são convertidos quando ele abrir. Cada pasta pode ser ligada/desligada.
- **Pasta de tarefas (automação)**: com o Mec Encoder aberto, coloque um .json com os arquivos e o preset na pasta de tarefas (Configurações › Automação › Abrir) e ele entra na fila e renderiza sozinho. O andamento vai para `<nome>.status.json` (situação, progresso, saída e erro de cada arquivo). Dá para pedir pasta de saída, sufixo, subpasta e trecho. O formato está em jobs\README.txt.
- **Linha de comando: mec.exe** (na pasta bin do app): `mec convert <arquivos ou pastas> --preset RAW`, com `--out`, `--suffix`, `--trim`, `--parallel`, `--dry-run` e `--json` (uma linha por evento). Também `mec presets`, `mec probe` e `mec engine`. Mesmos presets e mesmo motor do app. Configurações › Automação › Copiar caminho.
- O motor de render agora fica no núcleo, o mesmo para o app e o mec.exe.

## 0.2.5

**English**
- **Update** no longer opens a black command window while installing. Only the small Windows installer progress bar shows, and the app opens again by itself. (This update itself may still show the window one last time.)

**Português**
- **Atualizar** não abre mais uma janela preta de comando durante a instalação. Só aparece a barrinha de progresso do instalador do Windows, e o app abre de novo sozinho. (Esta atualização ainda pode mostrar a janela uma última vez.)

## 0.2.4

**English**
- **Save to**: each preset can save to the original's folder or to a **fixed folder** (e.g. D:\Renders). With **Keep folders**, files from a dragged folder go into the same subfolders inside it.
- **Name tags**: the **{ }** button next to Suffix inserts {date}, {time}, {res}, {fps}, {bits}, {n} (number in queue), {codec} and {preset}. The final file name shows next to "Output". Subfolder accepts tags too (e.g. {date} = one folder per day).
- **Clear error messages**: a failed video says what happened and what to do (disk full, file open in another program, drive disconnected, damaged file, graphics card busy…). **Try again** and **Copy error details** are on the video and in the right-click menu.
- **Queue is saved**: closing the app (or a crash) no longer loses the queue. What was rendering comes back ready, and the half-written file is deleted.
- **Trim**: mark **In** and **Out** on the timeline (I and O keys, or the buttons) and only that part is converted. Drag the edges to adjust; Duplicate lets you cut several parts of the same video. The camera timecode follows the start of the part. The original is never deleted when trimming.
- **When finished: Nothing · Sleep · Shut down**, next to the totals. You get 60 seconds to cancel, it only happens if the queue finished without errors, and it goes back to "Nothing" after use.
- **What's new** window after an update (also in the Mec Encoder menu).

**Português**
- **Salvar em**: cada preset pode salvar na pasta do original ou numa **pasta fixa** (ex.: D:\Renders). Com **Manter pastas**, os arquivos de uma pasta arrastada vão para as mesmas subpastas lá dentro.
- **Etiquetas no nome**: o botão **{ }** ao lado do Sufixo insere {data}, {hora}, {res}, {fps}, {bits}, {n} (número na fila), {codec} e {preset}. O nome final aparece ao lado de "Saída". A Subpasta também aceita etiquetas (ex.: {data} = uma pasta por dia).
- **Mensagens de erro claras**: um vídeo que falhou diz o que aconteceu e o que fazer (disco cheio, arquivo aberto em outro programa, disco desconectado, arquivo corrompido, placa de vídeo ocupada…). **Tentar de novo** e **Copiar detalhes do erro** ficam no vídeo e no botão direito.
- **Fila salva**: fechar o app (ou ele travar) não perde mais a fila. O que estava renderizando volta como pronto, e o arquivo pela metade é apagado.
- **Cortar trecho**: marque **Início** e **Fim** na linha do tempo (teclas I e O, ou os botões) e só esse pedaço é convertido. Arraste as bordas para ajustar; com Duplicar dá para tirar vários trechos do mesmo vídeo. O timecode da câmera acompanha o início do trecho. O original nunca é apagado quando você corta.
- **Ao terminar: Nada · Suspender · Desligar**, ao lado dos totais. Você tem 60 segundos para cancelar, só acontece se a fila terminou sem erro, e volta para "Nada" depois de usar.
- Janela de **Novidades** depois de atualizar (também no menu Mec Encoder).

## 0.2.3

**English**
- **Aspect ratio** (Video and Image): Source · 9:16 · 16:9 · 1:1 · 4:5 · 4:3 · 3:4 · 21:9, with **Fit: Crop** (fills the frame, cuts the edges from the center) or **Bars** (keeps the whole picture, adds black bars). Resolution shows the final size with the ratio applied, and the preview shows the result. Crop/bars run on the CPU (the GPU still decodes and encodes).
- Warning when an H.264 output would be larger than 4096 px on a side.
- Preset folders: same spacing between all folder rows, including "Presets".

**Português**
- **Proporção** (Vídeo e Imagem): Original · 9:16 · 16:9 · 1:1 · 4:5 · 4:3 · 3:4 · 21:9, com **Encaixe: Cortar** (preenche o quadro, corta as bordas pelo centro) ou **Barras** (mantém a imagem inteira, com barras pretas). A Resolução mostra o tamanho final já com a proporção, e a prévia mostra o resultado. Cortar/barras roda na CPU (a placa continua lendo e gravando).
- Aviso quando um H.264 passaria de 4096 px de lado.
- Pastas de presets: o mesmo espaço entre todas as linhas, inclusive "Presets".

## 0.2.2

**English**
- **Presets like HandBrake: everything in folders.** "Presets" is now the main folder (presets not in any folder), and every folder opens and closes on its own. Right-click a folder: New preset in this folder · Rename · Delete. Manage › Collapse all / Expand all. Deleting a folder never deletes presets.
- **Convert images**: PNG, JPG, WebP, BMP, TIFF, GIF and HEIC/AVIF (when FFmpeg can read the file) go into the same queue. New image presets (folder "Images"): **JPG 90**, **PNG** and **WebP 85**, with Format, Quality, Lossless (WebP), Resolution (Source · 50% · 25% · Custom) and Rotate. Transparent areas become white in JPG. Existing users get the image presets once.
- Small sizes show in KB in the estimated size.

**Português**
- **Presets como no HandBrake: tudo em pastas.** "Presets" agora é a pasta principal (presets que não estão em nenhuma pasta), e cada pasta abre e fecha sozinha. Botão direito numa pasta: Novo preset nesta pasta · Renomear · Excluir. Gerenciar › Recolher todas / Abrir todas. Excluir uma pasta nunca apaga presets.
- **Converter imagens**: PNG, JPG, WebP, BMP, TIFF, GIF e HEIC/AVIF (quando o FFmpeg consegue ler o arquivo) entram na mesma fila. Novos presets de imagem (pasta "Images"): **JPG 90**, **PNG** e **WebP 85**, com Formato, Qualidade, Sem perda (WebP), Resolução (Original · 50% · 25% · Personalizado) e Girar. No JPG, o que é transparente vira branco. Quem já usa o app recebe os presets de imagem uma vez.
- Tamanhos pequenos aparecem em KB no tamanho estimado.

## 0.2.1

**English**
- **Bitrate**: Auto now comes with its level right in the menu: Source · Auto · High · Auto · Balanced · Auto · Light · Manual, with an ⓘ explaining each one. The estimated size now follows the level.
- **Dropdowns**: clicking the same box again closes the menu.
- **Render again**: finished videos have a ↻ button (and right-click › Render again). The previous file is kept; the new one gets " (2)".
- **Duplicate** a video in the queue (right-click › Duplicate), e.g. to render the same file with different presets and compare times. While another copy is still in the queue, the original is never sent to the Recycle Bin.
- **Clear** is always visible: Remove finished · Remove all.

**Português**
- **Bitrate**: o Auto agora vem com o nível no próprio menu: Original · Auto · Alta · Auto · Equilibrada · Auto · Leve · Manual, com um ⓘ explicando cada um. O tamanho estimado agora acompanha o nível.
- **Menus suspensos**: clicar de novo na mesma caixa fecha o menu.
- **Renderizar de novo**: vídeos prontos têm um botão ↻ (e botão direito › Renderizar de novo). O arquivo anterior fica; o novo ganha " (2)".
- **Duplicar** um vídeo na fila (botão direito › Duplicar), por exemplo para renderizar o mesmo arquivo com presets diferentes e comparar os tempos. Enquanto houver outra cópia na fila, o original nunca vai para a Lixeira.
- **Limpar** sempre aparece: Tirar os prontos · Tirar todos.

## 0.2.0

**English**
- **Convert audio**: audio files (MP3, WAV, M4A, AAC, FLAC, OGG, AIFF…) now go into the same queue. New audio presets: **WAV** (24-bit), **MP3 320**, **AAC 256 (.m4a)** and **FLAC**, with Quality, Bits, Sample rate and Channels (all with Source). Pick an audio preset for a video to **extract its audio**. Existing users get the audio presets once; your own presets are not changed.
- **HDR → Rec. 709 is now Automatic / Off**: Automatic converts only when the video is HDR, so one preset works for SDR and HDR footage.
- **Auto bitrate level**: High · Balanced · Light (Light makes much smaller backups).
- **Protected presets**: if the presets file can't be fully read, the app keeps a copy (presets.broken-….json) and tells you, instead of silently going back to defaults. One broken preset no longer affects the others.
- **New defaults for new users** (only on first run): RAW, Backup, Proxy, Meta Glass and the audio presets. All video defaults use H.265 4:2:0 with Source bit depth, so they run on the GPU on any RTX 20/30/40/50, and Delete original starts off. On an RTX 50, a "Like the camera" (4:2:2) preset is added too.
- The CPU warning now says exactly why (4:2:2 or 10-bit H.264) and what to change to use the GPU. The line under the preview always shows the chroma (4:2:0 or 4:2:2).

**Português**
- **Converter áudio**: arquivos de áudio (MP3, WAV, M4A, AAC, FLAC, OGG, AIFF…) agora entram na mesma fila. Novos presets de áudio: **WAV** (24-bit), **MP3 320**, **AAC 256 (.m4a)** e **FLAC**, com Qualidade, Bits, Taxa e Canais (todos com Original). Escolha um preset de áudio para um vídeo para **extrair o áudio** dele. Quem já usa o app recebe os presets de áudio uma vez; os seus presets não mudam.
- **HDR → Rec. 709 agora é Automático / Desligado**: o Automático converte só quando o vídeo é HDR, então um preset só serve para vídeo normal e HDR.
- **Nível do bitrate Auto**: Alta · Equilibrada · Leve (o Leve deixa backups bem menores).
- **Presets protegidos**: se o arquivo de presets não puder ser lido por inteiro, o app guarda uma cópia (presets.broken-….json) e avisa, em vez de voltar aos padrões sem dizer nada. Um preset com problema não afeta mais os outros.
- **Padrões novos para quem baixar** (só na primeira vez): RAW, Backup, Proxy, Meta Glass e os presets de áudio. Todos os de vídeo usam H.265 4:2:0 com profundidade Original, então rodam pela placa em qualquer RTX 20/30/40/50, e o Apagar o original vem desligado. Numa RTX 50 entra também um preset "Igual à câmera" (4:2:2).
- O aviso de CPU agora diz o motivo certo (4:2:2 ou H.264 10-bit) e o que mudar para usar a placa. A linha embaixo da prévia sempre mostra o croma (4:2:0 ou 4:2:2).

## 0.1.8

**English**
- **"Like the camera" (e.g. Sony FX30 XAVC S)**: Codec, Chroma, Bit depth, FPS and Format now have **Source**. With all of them on Source, an FX30 file comes out H.264 4:2:2 10-bit, upright, in .mp4.
- New **Chroma** option: Source · 4:2:0 · 4:2:2. H.264 can now be 10-bit.
- On RTX 20/30/40 cards, 4:2:2 and 10-bit H.264 are encoded on the CPU (x264/x265), because their NVENC can't encode them. The app shows an orange warning. RTX 50 encodes them on the GPU.
- New **Format** option (Output panel): Source · MP4 · MOV. Source keeps the file's extension (.MP4 stays .mp4, iPhone .MOV stays .mov).
- **Copied PCM audio in .mp4** is now written like Sony does ("twos"), bit-identical to the original.
- **Camera timecode** is kept (e.g. FX30 07:51:07:46), so clips sync in Premiere.
- **AAC audio**: new **Quality** (Source · 128–320 kb/s) and **Sample rate** (Source · 44.1 · 48 kHz). Source uses the original audio's kb/s and rate. **Copy** is still the exact copy.

**Português**
- **"Igual à câmera" (ex.: Sony FX30 XAVC S)**: Codec, Croma, Profundidade, FPS e Formato agora têm **Original**. Com tudo em Original, um arquivo da FX30 sai H.264 4:2:2 10-bit, em pé, em .mp4.
- Nova opção **Croma**: Original · 4:2:0 · 4:2:2. O H.264 agora também pode ser 10-bit.
- Nas RTX 20/30/40, 4:2:2 e H.264 10-bit são gravados pela CPU (x264/x265), porque a NVENC delas não grava esses formatos. O app avisa em laranja. As RTX 50 gravam pela placa.
- Nova opção **Formato** (painel Saída): Original · MP4 · MOV. Original mantém a extensão do arquivo (.MP4 continua .mp4, .MOV do iPhone continua .mov).
- **Áudio PCM copiado em .mp4** agora é gravado do jeito da Sony ("twos"), idêntico bit a bit ao original.
- O **timecode da câmera** é mantido (ex.: FX30 07:51:07:46), para sincronizar no Premiere.
- **Áudio AAC**: nova **Qualidade** (Original · 128–320 kb/s) e **Taxa** (Original · 44,1 · 48 kHz). Original usa os kb/s e a taxa do áudio original. **Copiar** continua sendo a cópia exata.

## 0.1.7

**English**
- **FPS** now always has **Source**. With CFR it locks to the file's own frame rate (iPhone recorded at 60 → 60 constant; FX30 → 59.94). Picking a number while on VFR switches to CFR. The value that will come out shows under "FPS".
- **Bit depth** has **Source**: 8-bit stays 8-bit, 10-bit stays 10-bit (shown under "Bit depth").
- **HDR → Rec. 709**: the description moved to an ⓘ icon (hover to read). The "same bitrate as the source" note is gone.

**Português**
- **FPS** agora sempre tem **Original**. Com CFR, fixa no fps do próprio arquivo (iPhone gravado a 60 → 60 constante; FX30 → 59,94). Escolher um número com VFR ligado passa para CFR. O valor que vai sair aparece embaixo de "FPS".
- **Profundidade** tem **Original**: 8-bit continua 8-bit, 10-bit continua 10-bit (aparece embaixo de "Profundidade").
- **HDR → Rec. 709**: a descrição foi para o ícone ⓘ (passe o mouse). O aviso de "mesmo bitrate do original" saiu.

## 0.1.6

**English**
- **NVIDIA RTX 50 (Blackwell) reads 4:2:2 on the GPU**: Sony FX30/FX3 and other H.264/HEVC 4:2:2 files are decoded on the GPU and converted to 4:2:0 there. RTX 20/30/40 cards can't read 4:2:2, so those files keep rendering through the CPU (same result, just slower). If the GPU path fails on any file, the app falls back automatically.

**Português**
- **NVIDIA RTX 50 (Blackwell) lê 4:2:2 pela placa**: arquivos H.264/HEVC 4:2:2 da Sony FX30/FX3 e outros são lidos pela GPU e convertidos para 4:2:0 nela mesma. As RTX 20/30/40 não leem 4:2:2, então esses arquivos continuam renderizando pela CPU (mesmo resultado, só mais lento). Se o caminho pela placa falhar em algum arquivo, o app tenta outro jeito sozinho.

## 0.1.5

**English**
- **Render times**: each video shows elapsed time and time left while rendering, and how long it took when done (e.g. ✓ Done · 1:02). Below the queue: elapsed and time left for the whole queue, then “Last render: 2:04 · 3 videos”. The finish notice also says how long the queue took.
- **Faster with Sony FX30 (H.264 4:2:2 10-bit) and other files the GPU can't read**: they go straight to the CPU, and every pixel format conversion now uses all CPU threads (before, FFmpeg's automatic conversion used a single thread). Conversion to 4:2:0 happens before rotating, so rotating costs less.
- Editing a preset no longer repeats its name and color in the panel (they're in the presets at the top). Rename now happens right on the preset (right-click › Rename). Modified / Discard / Save changes only appear when something changed.

**Português**
- **Tempo de render**: cada vídeo mostra o tempo decorrido e quanto falta enquanto renderiza, e quanto levou quando termina (ex.: ✓ Pronto · 1:02). Embaixo da fila: tempo decorrido e quanto falta para a fila inteira e, depois, “Último render: 2:04 · 3 vídeos”. O aviso de fim também diz quanto a fila levou.
- **Mais rápido com Sony FX30 (H.264 4:2:2 10-bit) e outros arquivos que a placa não lê**: vão direto para a CPU, e toda conversão de formato agora usa todas as threads (antes a conversão automática do FFmpeg usava uma só). A passagem para 4:2:0 acontece antes de girar, então girar custa menos.
- Ao editar um preset, o nome e a cor não aparecem mais repetidos no painel (estão nos presets lá em cima). Renomear agora é direto no preset (botão direito › Renomear). Modificado / Descartar / Salvar alterações só aparecem quando algo mudou.

## 0.1.4

**English**
- **Faster renders**: the GPU now decodes the video (NVDEC) and does the scaling and 10→8-bit conversion (scale_cuda). Only rotation and HDR → Rec. 709 still run on the CPU; proxies are scaled before rotating, so the CPU only rotates a small frame. If GPU decoding fails on a file, the app falls back automatically.
- **Videos at the same time** (Settings › Performance): render 1, 2 or 3 videos at once. Default: 2.
- The queue shows the **speed** while rendering (e.g. 55% · 2.4×).
- **Render log** (Settings › Performance › Open): command, mode (GPU/CPU), speed and errors of each render.
- **Select several videos**: Ctrl+click, Shift+click or Ctrl+A. Any change in the panel (including Delete original) applies to all selected videos. Right-click: render, preset or remove the selection; dragging a preset onto a selected video applies it to all of them.

**Português**
- **Renders mais rápidos**: a placa agora lê o vídeo (NVDEC) e faz a redução e a conversão de 10 para 8-bit (scale_cuda). Só girar e HDR → Rec. 709 continuam na CPU; o proxy é reduzido antes de girar, então a CPU só gira um quadro pequeno. Se a leitura pela placa falhar num arquivo, o app tenta outro jeito sozinho.
- **Vídeos ao mesmo tempo** (Configurações › Desempenho): renderiza 1, 2 ou 3 vídeos juntos. Padrão: 2.
- A fila mostra a **velocidade** enquanto renderiza (ex.: 55% · 2,4×).
- **Registro de renders** (Configurações › Desempenho › Abrir): comando, modo (GPU/CPU), velocidade e erros de cada render.
- **Selecionar vários vídeos**: Ctrl+clique, Shift+clique ou Ctrl+A. Qualquer ajuste no painel (inclusive Apagar o original) vale para todos os selecionados. Botão direito: renderizar, trocar preset ou tirar a seleção da fila; arrastar um preset para um vídeo selecionado aplica em todos.

## 0.1.3

**English**
- **Preview shows the Output by default.** New **Compare** button puts Original and Output side by side.
- The line under the preview now shows **how the video will come out** (size, codec, fps CFR/VFR, color, rotation, estimated size), not the original file info.
- **Video** reorganized: Resolution, Bitrate, Codec, Bit depth, FPS, **VFR | CFR**, Rotate, Max quality, HDR → Rec. 709.
- Options are now **dropdown menus**, so the panel is cleaner.
- “Constant frame rate” switch replaced by **VFR | CFR** under FPS. Descriptions of Max quality and frame rate removed.
- The play button was removed from the preview (frame-by-frame and the timeline stay).

**Português**
- **A prévia mostra o Resultado por padrão.** Novo botão **Comparar** coloca Original e Resultado lado a lado.
- A linha embaixo da prévia agora mostra **como o vídeo vai ficar** (tamanho, codec, fps CFR/VFR, cor, rotação, tamanho estimado), não a informação do arquivo original.
- **Vídeo** reorganizado: Resolução, Bitrate, Codec, Profundidade, FPS, **VFR | CFR**, Girar, Qualidade máxima, HDR → Rec. 709.
- As opções agora são **menus suspensos**, o painel fica mais limpo.
- O botão “Manter frame rate constante” virou **VFR | CFR** embaixo do FPS. Saíram as descrições de Qualidade máxima e de frame rate.
- O botão de play saiu da prévia (quadro a quadro e a linha do tempo continuam).

## 0.1.2

**English**
- Mec Encoder menu: **Settings**, **Theme** (opens the theme choices), **Check for updates** and, at the bottom, the **version**, which opens the project page on GitHub.
- **Open presets folder** stays only in the Presets › Manage menu.

**Português**
- Menu do Mec Encoder: **Configurações**, **Tema** (abre as opções de tema), **Procurar atualizações** e, no final, a **versão**, que abre a página do projeto no GitHub.
- **Abrir pasta dos presets** fica só no menu Presets › Gerenciar.

## 0.1.1

**English**
- **New layout**: Presets › Video › Audio › Advanced on the right. Frame rate and HDR → Rec. 709 are now inside Video.
- **Output** (suffix, subfolder, delete original) moved to the bottom left, next to Render queue.
- **Rotate**: 0°, 90° clockwise, 180°, 90° counterclockwise. Turns a horizontal video upright.
- **Resolution** shows the exact output size (e.g. 540 × 960) and has a **Custom** option (width × height; leave one empty to keep the proportion).
- **Presets don't save by themselves anymore**: edit, then click **Save changes** (or **Discard**).
- Presets have **colors only** (no icons). Change the color by clicking the dot or with right-click › Color.
- **Preset folders**: create, rename, collapse and delete folders; **drag presets** to reorder them or move them into a folder. Right-click › Move to folder.
- **Open presets folder** (Manage menu and app menu).
- **Settings and theme** moved to the menu under the **Mec Encoder** name (top left).
- **OLED is the default theme.**
- The default presets are now **RAW, RAW HDR, Proxy and Meta HDR**.
- The rotation notice over the preview and “New videos use” on the main screen were removed (the latter is in Settings).
- Portable updates download the same .zip from the release page.

**Português**
- **Novo layout**: Presets › Vídeo › Áudio › Avançado à direita. Frame rate e HDR → Rec. 709 agora ficam dentro de Vídeo.
- **Saída** (sufixo, subpasta, apagar original) foi para o canto inferior esquerdo, perto do Renderizar fila.
- **Girar**: 0°, 90° horário, 180°, 90° anti-horário. Deixa em pé um vídeo gravado deitado.
- **Resolução** mostra o tamanho exato do resultado (ex.: 540 × 960) e tem a opção **Personalizado** (largura × altura; deixe uma vazia para manter a proporção).
- **Presets não salvam mais sozinhos**: edite e clique em **Salvar alterações** (ou **Descartar**).
- Presets têm **só cor** (sem ícone). Troque a cor clicando na bolinha ou com botão direito › Cor.
- **Pastas de presets**: crie, renomeie, recolha e exclua pastas; **arraste os presets** para reordenar ou colocar numa pasta. Botão direito › Mover para pasta.
- **Abrir pasta dos presets** (menu Gerenciar e menu do app).
- **Configurações e tema** foram para o menu no nome **Mec Encoder** (canto superior esquerdo).
- **OLED é o tema padrão.**
- Os presets padrão agora são **RAW, RAW HDR, Proxy e Meta HDR**.
- Saíram o aviso de rotação em cima da prévia e o “Vídeos novos usam” da tela principal (este continua nas Configurações).
- A atualização do portátil baixa o mesmo .zip da página de releases.

## 0.1.0 — first test build · primeira build de teste

**English**
- Converts with **NVIDIA NVENC** (H.265 / H.264, 8 or 10-bit). Without an NVIDIA card it falls back to the CPU and tells you.
- **Drop videos or whole folders** (subfolders included) from File Explorer, or use **+**.
- **Queue where each video has its own preset**; reorder by dragging, drag a preset onto a video, render one video or the whole queue.
- **Preview with real frames**: Original / Output shows the rotation, scale and color the render will produce. Drag the timeline to check any frame. Real audio waveform.
- **iPhone rotation fixed**: rotation is applied explicitly, so files never come out sideways.
- **Constant frame rate** (e.g. 59.94), **1080p by the shorter side** (vertical stays vertical), 50% / 25% proxies.
- **HDR (HLG/PQ) → Rec. 709** with the same filter chain HandBrake uses.
- Audio: AAC stereo/mono with track mapping (two mics → left/right), or copy. A/V sync, metadata copy. Tracks FFmpeg can't read (iPhone spatial audio) are skipped.
- Suffix, subfolder and **delete original** (only after the new file is checked; it goes to the Recycle Bin).
- **Presets**: create, rename, duplicate, delete, import Shutter Encoder `.enc`, export/import `.json`.
- **Show in folder**, finish sound, Windows notification when the app is in the background.
- **Updates inside the app**: when a new version is published, an “Update” button appears at the top. Presets and settings are kept.
- English and Portuguese; light, dark and OLED themes.

Known limits: video playback with sound in the preview comes later (frames and timeline already work).

**Português**
- Converte com **NVIDIA NVENC** (H.265 / H.264, 8 ou 10-bit). Sem placa NVIDIA, usa a CPU e avisa.
- **Arraste vídeos ou pastas inteiras** (com subpastas) do Explorador de Arquivos, ou use o **+**.
- **Fila em que cada vídeo tem o próprio preset**; reordene arrastando, arraste um preset até o vídeo, renderize um vídeo só ou a fila inteira.
- **Prévia com quadros reais**: Original / Resultado mostra a rotação, a escala e a cor que o render vai gerar. Arraste a linha do tempo para ver qualquer quadro. Forma de onda do áudio de verdade.
- **Rotação do iPhone resolvida**: a rotação é aplicada de forma explícita, o arquivo nunca sai deitado.
- **Frame rate constante** (ex.: 59,94), **1080p pelo lado menor** (vertical continua vertical), proxies 50% / 25%.
- **HDR (HLG/PQ) → Rec. 709** com a mesma sequência de filtros do HandBrake.
- Áudio: AAC estéreo/mono com escolha de faixas (dois microfones → esquerdo/direito), ou cópia. Sincronia A/V, cópia de metadados. Faixas que o FFmpeg não lê (áudio espacial do iPhone) são ignoradas.
- Sufixo, subpasta e **apagar o original** (só depois de conferir o arquivo novo; vai para a Lixeira).
- **Presets**: criar, renomear, duplicar, excluir, importar `.enc` do Shutter Encoder, exportar/importar `.json`.
- **Mostrar na pasta**, som ao terminar, notificação do Windows quando o app está em segundo plano.
- **Atualização dentro do app**: quando sair versão nova, aparece um botão “Atualizar” no topo. Presets e configurações continuam.
- Inglês e português; temas claro, escuro e OLED.

Limitação conhecida: reproduzir o vídeo com som na prévia chega depois (quadros e linha do tempo já funcionam).

## Design steps · Etapas de design

### Step 1.2: v2 chosen · v2 escolhida
**English**
- **v2 is the official layout.**
- **OLED theme** (pure black), in Settings › Appearance next to System, Light and Dark.
- **Render a single video**: hover a video and click ▶, or right-click › Render this video. The sound plays when that video is done.
- **Render queue** plays the sound once, when the whole queue is done.
- **Reorder the queue** by dragging videos, with spring animation.
- **Drag a preset onto a video** to change its preset, or onto the “use for all” area that appears at the top of the queue.
- **Use one preset for all videos**: layers button in the queue header, or right-click a preset.
- **Show in folder** (hover button or right-click). Finished videos open the converted file.
- Right-click menu on videos: render, show in folder, move to top, remove.
- **Collapsible Presets panel**; Video, Audio and the other sections also fold.
- **Smooth scrolling** with an elastic bounce at the ends.
- **Works with an empty queue**: you can edit presets with no videos; videos that still use an unchanged preset follow the edits.
- **Finish sound** with an on/off switch in Settings.
- Shortcuts: Space plays the preview, Delete removes the selected video, Esc closes menus.

**Português**
- **A v2 é o layout oficial.**
- **Tema OLED** (preto puro), em Configurações › Aparência, junto com Sistema, Claro e Escuro.
- **Renderizar um vídeo só**: passe o mouse no vídeo e clique em ▶, ou botão direito › Renderizar este vídeo. O som toca quando aquele vídeo termina.
- **Renderizar fila** toca o som uma vez, quando a fila inteira termina.
- **Reordenar a fila** arrastando os vídeos, com animação de mola.
- **Arrastar um preset até um vídeo** para trocar o preset dele, ou até a área “usar em todos” que aparece no topo da fila.
- **Usar um preset em todos os vídeos**: botão de camadas no topo da fila, ou botão direito no preset.
- **Mostrar na pasta** (botão ao passar o mouse ou botão direito). Vídeos prontos abrem o arquivo convertido.
- Menu de botão direito nos vídeos: renderizar, mostrar na pasta, mover para o topo, tirar da fila.
- **Painel de Presets recolhível**; Vídeo, Áudio e as outras seções também recolhem.
- **Scroll suave** com efeito elástico nas pontas.
- **Funciona com a fila vazia**: dá para editar os presets sem vídeos; os vídeos que usam o preset sem mudanças acompanham as edições.
- **Som ao terminar**, com botão para ligar/desligar nas Configurações.
- Atalhos: Espaço reproduz a prévia, Delete tira o vídeo selecionado, Esc fecha menus.

### Step 1.1: interface v2
**English**
- New **v2 layout**, more minimal: one surface with thin dividers, collapsible settings sections with a one-line summary, compact queue and presets. (v1 is still available while we choose.)
- Window controls moved to the **Windows position** (top right), with a modern look.
- **English is now the main language**, with Portuguese in Settings.
- **Drop folders**: every video inside, subfolders included, is added to the queue. The folder path shows next to each video.
- **Default preset for new videos**, chosen in the drop area or in Settings.
- **8-bit / 10-bit** option.
- **Advanced** section: **A/V sync** and **copy metadata**.
- **Settings**: language, appearance (system, light, dark), default preset, clear queue when finished, notify when finished.
- Frame rate option renamed to **Constant frame rate**.
- HDR → Rec. 709 now documented to use the exact HandBrake filter chain.

**Português**
- Novo **layout v2**, mais minimalista: uma superfície só com divisórias finas, seções de ajustes que abrem e fecham com resumo de uma linha, fila e presets compactos. (A v1 continua disponível até a escolha.)
- Botões da janela no **padrão do Windows** (canto superior direito), com visual moderno.
- **Inglês agora é o idioma principal**, com português nas Configurações.
- **Arrastar pastas**: todos os vídeos de dentro, inclusive das subpastas, entram na fila. O caminho da pasta aparece em cada vídeo.
- **Preset padrão para vídeos novos**, escolhido na área de arrastar ou nas Configurações.
- Opção **8-bit / 10-bit**.
- Seção **Avançado**: **sincronia A/V** e **copiar metadados**.
- **Configurações**: idioma, aparência (sistema, claro, escuro), preset padrão, limpar a fila ao terminar, avisar quando terminar.
- Opção de frame rate renomeada para **Manter frame rate constante**.
- HDR → Rec. 709 documentado com a mesma sequência de filtros do HandBrake.

### Step 1: interface · Etapa 1: interface
**English**
- Three-column layout: **Queue**, **Preview** and **Presets/Settings**; dark and light themes.
- Each queued video shows the **preset it will use**; `*` marks a change from the preset.
- **Automatic warning** when a video is HDR and the preset doesn't convert it.
- **Original / Output** preview with resolution, codec, fps and color, plus a rotation notice.
- **Save to preset** and **Apply to all**.

**Português**
- Layout em três colunas: **Fila**, **Prévia** e **Presets/Ajustes**; temas escuro e claro.
- Cada vídeo da fila mostra o **preset que vai usar**; `*` indica ajuste diferente do preset.
- **Aviso automático** quando o vídeo é HDR e o preset não converte.
- Prévia **Original / Resultado** com resolução, codec, fps e cor, mais aviso de rotação.
- **Salvar no preset** e **Aplicar a todos**.
