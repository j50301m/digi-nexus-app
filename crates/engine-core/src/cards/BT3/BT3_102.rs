//! BT3-102 Code Cracking（クラッカー！！） — Yellow Option, play cost 4.
//! Effect: [Main] Your opponent may trash the top card of their security stack. If they don't,
//!           trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security
//!           stack.)
//! Inherited: (none)
//! Security: (none)
//!
//! `[Main]` — an OPPONENT yes/no (`Ctx::pick_yesno_for_prompt`, chooser = opponent). The card names
//! the card it acts on ("the top card of their security stack"), so there is nothing to choose but
//! yes or no: §3-7-2 makes the security stack a private area and §3-1-2-2-1 lets NEITHER player look
//! at its content or order, and no card text here authorises a look (§1-3-1). Yes → trash their
//! security TOP (`Op::TrashSecurityTop{opp, 1}`). No, or an empty security stack (§15-9: nothing to
//! offer) → ＜Recovery +1 (Deck)＞ for the CONTROLLER (`Op::ToSecurityFromDeck{controller, 1}` —
//! "your deck → your security").

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_102::OPP_TRASH_TOP;

fn main_opponent_choice(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    // The opponent decides whether to trash their security TOP (chooser = opponent).
    let trashes =
        ctx.game.security_len(opp) > 0 && ctx.pick_yesno_for_prompt(opp, &OPP_TRASH_TOP)?;
    if !trashes {
        return recover(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashSecurityTop { player: opp, n: 1 }],
        |ctx, applied| {
            if applied.count(0) == 0 {
                recover(ctx)
            } else {
                Ok(Outcome::Nothing)
            }
        },
    ))
}

fn recover(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-102",
    name: "クラッカー！！",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main]",
            "【メイン】",
            "【主要】",
            "【主要】",
        )),
        text: PromptText::new(
            "[Main] Your opponent may trash the top card of their security stack. If they don't, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【メイン】相手は、相手のセキュリティを上から1枚破棄できる。破棄しなかったとき、自分は≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
            "【主要】對方可從對方的安全區最上面廢除1張卡片。不廢除時，我方則《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【主要】对方可以丢弃其安防区最上方的1张卡牌。当没有丢弃卡牌时，我方《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| main_opponent_choice(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL_SRC: CardDef = CardDef {
        number: "T-YSRC",
        name: "Yellow Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The opponent CHOOSES to trash their security top → their top is trashed, no Recovery.
    #[test]
    fn opponent_trashes_their_security_top() {
        let reg = Registry::new(vec![&CARD, &YEL_SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT3-102".into()];
        g.players[0].battle = vec![inst(20, &["T-YSRC"])]; // §4-22 yellow colour
        g.players[0].deck = vec!["T-YSRC".into()]; // controller's deck (would feed Recovery)
        g.players[0].security = vec!["T-FILL".into()]; // controller security stays put
        g.players[1].security = vec!["T-FILL".into(), "T-YSRC".into()]; // bottom, top
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("decision");
        assert_eq!(d.chooser, 1, "the OPPONENT decides whether to trash");
        // §3-7-2 / §3-1-2-2-1: they answer yes/no — the stack is never listed to anyone.
        assert_eq!(
            d.kind,
            DecisionKind::YesNo,
            "the opponent is asked a question, not shown their security stack"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // they trash 1
        let c = e.committed();
        assert_eq!(
            c.players[1].security,
            vec!["T-FILL".to_string()],
            "opponent top trashed"
        );
        assert_eq!(c.players[0].security.len(), 1, "controller got NO Recovery");
    }

    // The opponent DECLINES → the controller triggers ＜Recovery +1 (Deck)＞.
    #[test]
    fn opponent_declines_controller_recovers() {
        let reg = Registry::new(vec![&CARD, &YEL_SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT3-102".into()];
        g.players[0].battle = vec![inst(20, &["T-YSRC"])];
        g.players[0].deck = vec!["T-YSRC".into()]; // top of controller's deck → security
        g.players[0].security = vec!["T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-YSRC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "opponent security untouched"
        );
        // ＜Recovery +1 (Deck)＞: the controller's deck top moved onto their security.
        assert_eq!(
            c.players[0].security.len(),
            2,
            "controller gained 1 security from their deck"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the deck top was placed onto security"
        );
    }

    // An EMPTY opponent security stack → "may trash" is impossible (they don't) → controller recovers.
    #[test]
    fn empty_opponent_security_triggers_recovery() {
        let reg = Registry::new(vec![&CARD, &YEL_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT3-102".into()];
        g.players[0].battle = vec![inst(20, &["T-YSRC"])];
        g.players[0].deck = vec!["T-YSRC".into()];
        g.players[1].security = vec![]; // empty → forced "they don't"
        let mut e = Engine::new(g, &reg);
        // §15-9: with no security card there is nothing to offer — nothing is asked.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "controller recovered 1");
    }
}
