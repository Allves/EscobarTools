# EscobarTools

Ferramenta auxiliar para Ragnarok Online (pré-renovação 99/70).

## Capturas de tela

| Início (Autopot, Atalhos e Skill Spammer) | Autobuff (Skills, Stuffs e Auto Switch) |
| :---: | :---: |
| ![Início](docs/screenshots/home.png) | ![Autobuff](docs/screenshots/autobuff.png) |

| Macros (ATK × DEF, Songs e Switch) | Macro Livre |
| :---: | :---: |
| ![Macros](docs/screenshots/macros.png) | ![Macro Livre](docs/screenshots/macro-livre.png) |

| Rédea | Monitor de Preços EDDA |
| :---: | :---: |
| ![Rédea](docs/screenshots/redea.png) | ![Monitor de Preços EDDA](docs/screenshots/monitor.png) |

| Perfis (com perfil automático por personagem) | Ajustes (28 Temas, Fonte e Bandeja) |
| :---: | :---: |
| ![Perfis](docs/screenshots/perfis.png) | ![Ajustes](docs/screenshots/settings.png) |

## Funcionalidades

- **Autopot** de HP/SP e **Autopot Yggdrasil**, com troca de equipamento antes e depois de potar.
- **Teclas prioritárias** (até 3, ex.: Asa de Mosca, Asa de Borboleta, Teleporte): cada toque pausa autopot, autobuff e auto switch por 500 ms, então dá para apertar repetidamente sem o autopot "roubar" a vez.
- **Autobuff de Skills** apenas com skills que podem ser usadas em si mesmo, incluindo as skills customizadas do servidor (Sentido Sobrenatural, Umbrologia, Milagre e União Solar, Lunar e Estelar).
- **Autobuff de Itens**: poções, conversores, comidas (incluindo Palitos e Bolinho Divino), caixas e pergaminhos, além dos consumíveis do servidor (Essência das Trevas, X Prateado, Repelente de Scaraba, Espírito Natalino, Poção Mental).
- **Debuffs**: cura automática de status negativos (Petrificação, Congelamento, Sono, Cegueira, Silêncio, Maldição etc.).
- **Skill Spammer**, **Skill Timer**, **Macro Songs**, **Macro Switch**, **ATK x DEF**, **Auto Switch** e **AutoSwitch Heal**.
- **Macro Livre**: sequência de teclas e cliques com tempo exato em ms, gravação, gatilho por tecla ou botão do mouse. Só lê teclas, nunca a memória do jogo, e toda execução exige apertar o gatilho.
- **Rédea**: desmontar ao atacar ou por teclas escolhidas, usar Asa de Mosca montado e montar sozinho após X segundos parado (opcional).
- **Monitor de Preços EDDA**: alertas do mercado do Edda World, com busca, histórico e aviso do Windows. Consulta só o site, nunca a memória do jogo, e não envia teclas.
- **Transfer Item** (Alt + clique direito) para mover itens entre armazém e inventário.
- **Perfis**: criar, duplicar, renomear e remover configurações na pasta `Profile`, carregando automaticamente o último perfil utilizado. Cada perfil tem um backup diário (`.json.bak`), restaurado sozinho se o arquivo se corromper.
- **Perfil automático por personagem** (opcional): vincule um personagem a um perfil em *Ajustes → Perfis* e ele é carregado quando o personagem entra no jogo.
- **Contagem de poções**: estimativa de usos de HP, SP e Yggdrasil, com aviso do Windows ao chegar no número escolhido.
- Pausas automáticas: na cidade, com o chat aberto e em personagem competitivo, com badges ao vivo na barra superior.
- **28 temas** (14 escuros com *Edda* como padrão + 14 claros), escolhidos em uma lista com troca *Escuro/Claro*, escolha de fonte (`Segoe UI` ou `egui padrão`) e **minimizar para a bandeja do sistema**.
- **Auto-atualizador integrado** via GitHub Releases preservando perfis e servidores customizados.

Todos os IDs de status foram conferidos com a tabela `efstids.lub` do cliente.

## Instalação

1. Extraia o `.zip` da release em qualquer pasta.
2. Execute o `EscobarTools.exe` (ele pede permissão de administrador para enviar teclas ao jogo).
3. Abra o jogo. O EscobarTools conecta sozinho ao primeiro cliente listado em `supported_servers.json`.

## Perfil automático por personagem

1. Entre no jogo com o personagem. O nome dele aparece em **Char**, no topo do EscobarTools.
2. Escolha o perfil desejado no seletor **Perfil**, também no topo.
3. Em **Ajustes → Perfis**, clique em **Usar 'Perfil' sempre com Personagem**.

Repita com cada personagem. Para remover um vínculo, clique nele na mesma tela.

> **Atenção:** quando o perfil muda sozinho, **AUTO e HEAL são desligados**. Ligue-os de novo para continuar. Com o EscobarTools na bandeja, a troca pode acontecer só quando a janela for aberta.

Um perfil escolhido manualmente continua em uso até você trocar de personagem ou reabrir o EscobarTools.

## Configuração do cliente

O arquivo `supported_servers.json` (ao lado do exe) diz qual processo é o jogo e onde ler HP, SP e nome na memória:

```json
[
  {
    "name": "NomeDoExecutavel",
    "description": "Meu Servidor",
    "hpAddress": "015D8668",
    "nameAddress": "015DB2B8",
    "mapAddress": "011EDEE8",
    "chatAddress": "012A714C",
    "statusOffset": "474"
  }
]
```

`mapAddress`, `chatAddress` e `statusOffset` (distância da lista de buffs até o endereço do HP) são opcionais; sem `chatAddress` e `statusOffset`, valem os valores do exemplo.

Se o cliente for atualizado e os endereços deixarem de valer, o EscobarTools pausa o que depende do jogo e avisa. Nesse caso, esses endereços precisam ser atualizados.

Se algo der errado, o `EscobarTools.log` (ao lado do exe) registra conexões e erros. Ele fica só no seu computador.

## Compilando

O EscobarTools é escrito em **Rust + egui** dentro da pasta `native/`. Com o toolchain Rust (`x86_64-pc-windows-gnullvm`) instalado:

```powershell
powershell -ExecutionPolicy Bypass -File .\native\build-release.ps1
```

O executável único sai em `native\target\x86_64-pc-windows-gnullvm\release\EscobarTools.exe`. Para rodar os testes unitários, adicione `-RunTests`.

## Créditos

Baseado no projeto 4RTools, distribuído sob a licença MIT (veja `LICENSE`).
