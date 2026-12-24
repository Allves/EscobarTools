# EscobarTools

Ferramenta auxiliar para Ragnarok Online (pré-renovação 99/70).

## Capturas de tela

| Início (Autopot, Atalhos e Skill Spammer) | Autobuff (Skills, Stuffs e Auto Switch) |
| :---: | :---: |
| ![Início](docs/screenshots/home.png) | ![Autobuff](docs/screenshots/autobuff.png) |

| Macros (ATK × DEF, Songs e Switch) | Ajustes (28 Temas, Fonte e Bandeja) |
| :---: | :---: |
| ![Macros](docs/screenshots/macros.png) | ![Ajustes](docs/screenshots/settings.png) |

## Funcionalidades

- **Autopot** de HP/SP e **Autopot Yggdrasil**, com troca de equipamento antes e depois de potar.
- **Teclas prioritárias** (até 3, ex.: Asa de Mosca, Asa de Borboleta, Teleporte): cada toque pausa autopot, autobuff e auto switch por 500 ms, então dá para apertar repetidamente sem o autopot "roubar" a vez.
- **Autobuff de Skills** apenas com skills que podem ser usadas em si mesmo, incluindo as skills customizadas do servidor (Sentido Sobrenatural, Umbrologia, Milagre e União Solar, Lunar e Estelar).
- **Autobuff de Itens**: poções, conversores, comidas (incluindo Palitos e Bolinho Divino), caixas e pergaminhos, além dos consumíveis do servidor (Essência das Trevas, X Prateado, Repelente de Scaraba, Espírito Natalino, Poção Mental).
- **Debuffs**: cura automática de status negativos (Petrificação, Congelamento, Sono, Cegueira, Silêncio, Maldição etc.).
- **Skill Spammer**, **Skill Timer**, **Macro Songs**, **Macro Switch**, **ATK x DEF**, **Auto Switch** e **AutoSwitch Heal**.
- **Macro Livre**: sequência de teclas e cliques com tempo exato em ms, gravação, gatilho por tecla ou botão do mouse. Só lê teclas, nunca a memória do jogo, e toda execução exige apertar o gatilho.
- **Rédea**: desmontar ao atacar ou por teclas escolhidas, usar Asa de Mosca montado e montar sozinho após X segundos parado (opcional).
- **Monitor de Preços**: alertas do mercado do Edda World, com busca, histórico e aviso do Windows. Consulta só o site, nunca a memória do jogo, e não envia teclas.
- **Transfer Item** (Alt + clique direito) para mover itens entre armazém e inventário.
- **Perfis**: criar, duplicar, renomear e remover configurações na pasta `Profile`, carregando automaticamente o último perfil utilizado.
- Pausas automáticas: na cidade, com o chat aberto e em personagem competitivo, com badges ao vivo na barra superior.
- **28 temas** (14 escuros com *Edda* como padrão + 14 claros), escolhidos em uma lista com troca *Escuro/Claro*, escolha de fonte (`Segoe UI` ou `egui padrão`) e **minimizar para a bandeja do sistema**.
- **Auto-atualizador integrado** via GitHub Releases preservando perfis e servidores customizados.

Todos os IDs de status foram conferidos com a tabela `efstids.lub` do cliente.

## Instalação

1. Extraia o `.zip` da release em qualquer pasta.
2. Execute o `EscobarTools.exe` (ele pede permissão de administrador para enviar teclas ao jogo).
3. Abra o jogo. O EscobarTools conecta sozinho ao primeiro cliente listado em `supported_servers.json`.

## Configuração do cliente

O arquivo `supported_servers.json` (ao lado do exe) diz qual processo é o jogo e onde ler HP, SP e nome na memória:

```json
[
  {
    "name": "NomeDoExecutavel",
    "description": "Meu Servidor",
    "hpAddress": "015D8668",
    "nameAddress": "015DB2B8"
  }
]
```

Se o cliente for atualizado e o HP ou o nome pararem de aparecer, esses endereços precisam ser atualizados.

## Compilando

O EscobarTools é escrito em **Rust + egui** dentro da pasta `native/`. Com o toolchain Rust (`x86_64-pc-windows-gnullvm`) instalado:

```powershell
powershell -ExecutionPolicy Bypass -File .\native\build-release.ps1
```

O executável único sai em `native\target\x86_64-pc-windows-gnullvm\release\EscobarTools.exe`. Para rodar os testes unitários, adicione `-RunTests`.

## Créditos

Baseado no projeto 4RTools, distribuído sob a licença MIT (veja `LICENSE`).
