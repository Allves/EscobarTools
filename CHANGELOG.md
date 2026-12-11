# Changelog

## [v1.0.0] - 11/12/2026

Primeira versão do EscobarTools, baseada no 4RTools.

### Adicionado
- Até 3 teclas prioritárias; cada toque pausa as ações automáticas por 500 ms.
- Skills: Assobio, Beijo da Sorte, Serviço para Você, Sacrifício do Mártir, Corpo Fechado, Sentido Sobrenatural e Umbrologia.
- Itens: Essência das Trevas, X Prateado, Repelente de Scaraba, Espírito Natalino, Bolinho Divino, Pergaminho de Esquiva Apurada, Pergaminho de Precisão Apurada e Pergaminho de Magnificat.
- Debuffs: Petrificação, Congelamento, Sono e Cegueira.
- Tema noturno com a paleta do eddaworld.com.br e novo ícone.

### Alterado
- IDs de status conferidos com o cliente EddaWorld (Frenesi, Provocar/Aloe Vera, Kaite, Corrida, Manual de Combate, Milagre, União, Poção Mental, Impacto Explosivo, Palitos, Personagem Competitivo).
- Conexão automática usa os clientes de `supported_servers.json` (padrão: EddaWorld).
- Perfis antigos são convertidos ao carregar e perdem só as entradas que não existem mais.

### Removido
- Skills e itens de 3ª/4ª classe, de classes que não existem no servidor e de renovação.
- Skills que exigem alvo (não funcionam no autobuff).
- MasterBall (troca de pets e Célia), Vajra e Pergaminho do Éden.
- Pergaminhos que não existem no servidor (Proteção Química, Link, Monster Transform, Angeling).
- Links e atualizador do projeto anterior.
