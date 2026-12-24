# Changelog

## [v1.2.0] - 24/12/2026

- **Temas:** 10 paletas novas, cada uma em versão escura e clara (Catppuccin, Rosé Pine, Tokyo Night, Everforest, Gruvbox, Kanagawa, Dracula, Solarized, Flexoki e Nord). O tema agora é escolhido em uma lista, com troca *Escuro/Claro* ao lado. Os 8 temas anteriores continuam.

## [v1.1.1] - 24/12/2026

- O botão principal de ligar e desligar agora se chama **AUTO**.
- **Monitor de Preços:** removida a mensagem sobre o Monitor Edda.

## [v1.1.0] - 24/12/2026

- **Monitor de Preços** (aba nova): avisa quando um item aparece no mercado do Edda World por um preço máximo, abaixo do preço de mercado ou sempre que estiver à venda, com filtros de refino, cartas e quantidade. Inclui busca no mercado, histórico, pausa, horário de silêncio, importar e exportar. Clicar no aviso do Windows copia o `@abrirloja`.
  - Só consulta o site com algum alerta ativo ou ao abrir a busca, e no máximo a cada 15 minutos nas consultas automáticas. Funciona com o AUTO desligado, enquanto o EscobarTools estiver aberto.
  - Alertas do antigo Monitor Edda são trazidos na primeira abertura.
- **Macro Livre** (aba *Macros*): editor tecla → delay → tecla com `Click`, gravação com tempos reais, modos *uma vez*, *N vezes* (até 50) e *enquanto segurar*, tempo *Exato* ou *AHK (Sleep)* e tecla própria de ON/OFF.
- **Rédea** (aba própria): Asa de Mosca e Asa Ilimitada montado (desmonta, espera e usa a asa), desmontar por até 3 teclas de skill e montar sozinho após X segundos sem apertar nada (desligado por padrão).
- **Desmontar ao atacar:** a tecla da Rédea agora é apertada uma vez, com uma única nova tentativa após 600 ms, para não remontar durante o spam.
- **Yggdrasil:** funciona separada da poção normal e tem preferência sobre ela. Nenhuma poção é usada com o personagem morto.
- **Debuffs:** cooldown ajustável para repetir a mesma tecla de cura (200 ms por padrão).
- **Autobuff:** com Quagmire ou Diminuir Agilidade, só os buffs bloqueados são pulados; os demais continuam.
- **Cidade:** endereço do mapa do EddaWorld incluído e lista de cidades ampliada, para as pausas na cidade funcionarem.
- **Correção:** nos temas claros, os nomes dos perfis (e outros textos em negrito, como `HP`/`SP` e os servidores) apareciam em branco.

## [v1.0.0] - 15/12/2026

Lançamento oficial do **EscobarTools** (nativo em Rust + egui).

### Funcionalidades
- **Executável único e leve (~4,2 MB)**, baixo consumo de memória e ~0% de CPU ociosa/em spam.
- **Tela inicial unificada e responsiva:** `Autopot` (HP/SP com troca de equipamento antes/depois), `Yggdrasil`, `AutoSwitch Heal`, `Skill Timer`, `Atalhos Rápidos` (`Transfer Item` + até 3 teclas prioritárias com pausa de 500 ms) e `Skill Spammer` (modos *Compatibility*, *Speed boost* e *Síncrono*, com *Mouse Flick* e *No Shift*).
- **Autobuff & Debuffs:** skills, itens/consumíveis, `Auto Switch`, `Status Recovery` em grupo e debuffs individuais, com busca instantânea, filtro `Ativos (N)` e indicador ao vivo dos status ativos no personagem.
- **Macros dinâmicos:** `ATK × DEF`, `Macro Songs` e `Macro Switch` com adição/remoção ilimitada de blocos e recolhimento automático de blocos vazios.
- **Perfis:** criar, duplicar, renomear e remover perfis na pasta `Profile/`, carregando automaticamente o último perfil utilizado (`app_state.json`).
- **8 temas integrados** (4 escuros com *Edda* como padrão: *Edda*, *Midnight*, *Darcula*, *One Dark Pro*; e 4 claros: *Desert Sage*, *Rose Blush*, *Nordic Snow*, *Latte Mint*) + opção de fonte (**Segoe UI** ou **egui padrão**).
- **Minimizar para a bandeja do sistema (System Tray)** com menu de contexto (`Abrir`, `AUTO ON/OFF`, `HEAL ON/OFF` e `Sair`).
- **Badges ao vivo na barra superior** (mapa atual, `Cidade`, `Chat`, `Rédea`, `Verificação`), clique direito para limpar qualquer tecla e detector de conflito de teclas.
- **Auto-atualizador nativo** via GitHub Releases preservando perfis, servidores customizados e preferências.
