//! BT14-041 Seraphimon（セラフィモン） — Digimon / Yellow / Lv.6 / DP 12000 / play 12 / digivolve Yellow 4 from Lv.5
//!   / Mega / Vaccine
//! Traits: Seraph · Three Great Angels
//! [Effect]
//!   [When Digivolving] ＜Recovery +1 (Deck)＞
//!   [All Turns][Once Per Turn] When a card is added to your security stack, 1 of your opponent's
//!     Digimon gets -7000 DP and this Digimon gains ＜Security A. +1＞ for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2414 — even if the net security count is unchanged (a card added AND removed), the trigger
//!   "when a card is ADDED" still fires (the add is the event, not the net count) ⇒ gate on the
//!   `CardAddedToSecurity` event alone, not on a count delta.
//!
//! References: §16-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_041::MINUS_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

fn on_card_added_to_security(ctx: &Ctx) -> RunResult {
    // "added to YOUR security stack": the event's `player` must be the controller. [All Turns]: no
    // turn gate (Q2414: the add alone triggers it).
    let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your opponent's Digimon gets -7000 DP" (mandatory pick when a target exists).
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)? {
        ops.push(Op::ModifyDp {
            iid,
            delta: -7000,
            duration: Duration::ThisTurn,
        });
    }
    // "this Digimon gains ＜Security A. +1＞ for the turn" — fires regardless of the debuff target.
    ops.push(Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-041",
    name: "セラフィモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::SERAPH,
        crate::TypeTrait::THREE_GREAT_ANGELS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Recovery +1 (Deck)＞",
                "【進化時】≪リカバリー+1《デッキ》≫",
                "【進化時】《復活+1《卡組》》",
                "【进化时】《恢复+1〈卡组〉》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a card is added to your security stack, 1 of your opponent's Digimon gets -7000 DP and this Digimon gains ＜Security A. +1＞ for the turn.",
                "【お互いのターン】［ターンに1回］自分のセキュリティが増えたとき、ターン終了まで、相手のデジモン1体をDP-7000し、このデジモンは≪Sアタック+1≫を得る。",
                "【雙方回合】［每回合1次］我方安全區卡片增加時，在回合結束前，對方1隻數碼寶貝的DP值-7000，此數碼寶貝獲得《S攻擊+1》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌增加时，直到回合结束为止，对方1只数码宝贝的DP-7000，且此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToSecurity,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_card_added_to_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] ＜Recovery +1＞ then the CardAddedToSecurity box (triggered by that very add):
    // -7000 to a foe + self ＜Security A. +1＞.
    #[test]
    fn digivolve_recovers_then_minus_and_grants_seca() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT14-041".into()];
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()]; // §8-1-3 draw + the Recovery card
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added a security card"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000,
            "the foe got -7000 (12000 → 5000)"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Seraphimon gained ＜Security A. +1＞ for the turn"
        );
    }
}
