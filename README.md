# EscobarTools

Ferramenta auxiliar do servidor **EscobarRO** (cliente EddaWorld, pré-renovação 99/70).

## Funcionalidades

- **Autopot** de HP/SP e **Autopot Yggdrasil**, com troca de equipamento antes e depois de potar.
- **Teclas prioritárias** (até 3, ex.: Asa de Mosca, Asa de Borboleta, Teleporte): cada toque pausa autopot, autobuff e auto switch por 500 ms, então dá para apertar repetidamente sem o autopot "roubar" a vez.
- **Autobuff de Skills** apenas com skills que podem ser usadas em si mesmo, incluindo as skills customizadas do servidor (Sentido Sobrenatural, Umbrologia, Milagre e União Solar, Lunar e Estelar).
- **Autobuff de Itens**: poções, conversores, comidas (incluindo Palitos e Bolinho Divino), caixas e pergaminhos, além dos consumíveis do servidor (Essência das Trevas, X Prateado, Repelente de Scaraba, Espírito Natalino, Poção Mental).
- **Debuffs**: cura automática de status negativos (Petrificação, Congelamento, Sono, Cegueira, Silêncio, Maldição etc.).
- **Skill Spammer**, **Skill Timer**, **Macro Songs**, **Macro Switch**, **ATK x DEF**, **Auto Switch** e **AutoSwitch Heal**.
- **Transfer Item** (Alt + clique direito) para mover itens entre armazém e inventário.
- **Perfis**: várias configurações salvas na pasta `Profile`.
- Pausas automáticas: na cidade, com o chat aberto e em personagem competitivo.
- Tema noturno com a paleta do site do EddaWorld.

Todos os IDs de status foram conferidos com o `efstids.lub` do cliente EddaWorld.

## Instalação

1. Extraia o `.zip` da release em qualquer pasta.
2. Execute o `EscobarTools.exe` (ele pede permissão de administrador para enviar teclas ao jogo).
3. Abra o jogo. O EscobarTools conecta sozinho ao primeiro cliente listado em `supported_servers.json`.

## Configuração do cliente

O arquivo `supported_servers.json` (ao lado do exe) diz qual processo é o jogo e onde ler HP, SP e nome na memória:

```json
[
  {
    "name": "EddaWorld",
    "description": "EddaWorld",
    "hpAddress": "015D8668",
    "nameAddress": "015DB2B8"
  }
]
```

Se o cliente for atualizado e o HP ou o nome pararem de aparecer, esses endereços precisam ser atualizados.

## Compilando

Abra o `EscobarTools.sln` no Visual Studio 2022 (.NET Framework 4.7.2) e compile em **Release**. O executável sai em `bin\Release\EscobarTools.exe` com as dependências embutidas.

## Créditos

Baseado no projeto 4RTools, distribuído sob a licença MIT (veja `LICENSE`).
