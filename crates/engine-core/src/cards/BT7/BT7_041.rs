//! BT7-041 Kazuchimon（カヅチモン） — Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega, [Shaman], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 5.
//! Effect: [When Digivolving] If you have 3 or more security cards, gain 2 memory. If you have 2 or
//!         fewer security cards, you may ＜Recovery +1 (Deck)＞ until there are 3 cards in your
//!         security stack. (Place the top card of your deck on top of your security stack.)
//!         [Your Turn] While you have 3 or more security cards, this Digimon gains ＜Security Attack
//!         +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1571.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_041::RECOVERY_GATE;

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    if sec >= 3 {
        // "If you have 3 or more security cards, gain 2 memory."
        return Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]));
    }
    // "If you have 2 or fewer security cards, you may ＜Recovery +1 (Deck)＞ until there are 3 cards."
    // Recover exactly enough to reach 3 (a single batched ＜Recovery＞), optional.
    let need = (3 - sec) as u8; // sec <= 2 here, so need is 1..=3 (or 3 at 0)
    if need == 0 {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&RECOVERY_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: need,
    }]))
}

/// box 2: ＜Security Attack +1＞ while the controller has ≥3 security (static count read).
fn security_attack_while_three_condition(pctx: &PersistentCtx) -> bool {
    let sec = pctx.game.security_len(pctx.controller);
    sec >= 3
}

pub static CARD: CardDef = CardDef {
    number: "BT7-041",
    name: "カヅチモン",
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
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SHAMAN],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: security_attack_while_three_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    effect_texts: &[EffectText {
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
            "[When Digivolving] If you have 3 or more security cards, gain 2 memory. If you have 2 or fewer security cards, you may ＜Recovery +1 (Deck)＞ until there are 3 cards in your security stack. (Place the top card of your deck on top of your security stack.)",
            "【進化時】自分のセキュリティが3枚以上のとき、メモリーを+2する。自分のセキュリティが2枚以下のとき、自分のセキュリティが3枚になるように≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）できる。",
            "【進化時】我方安全區有3張卡片以上時，記憶體+2。我方安全區有2張卡片以下時，可以使用《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）使我方安全區卡片增加至3張。",
            "【进化时】当我方持有3张或更多的安防卡牌时，内存值+2。当我方持有的安防卡牌不多于2张时，可以《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）直到我方持有的安防卡牌变为3张。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn digivolve_into(security: usize, deck: usize, recover: bool) -> Game {
        let reg = Registry::new(vec![&CARD, &SRC5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT7-041".into()];
        g.players[0].deck = vec!["T-FILL".into(); deck];
        g.players[0].security = vec!["T-FILL".into(); security];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(recover))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        e.committed().clone()
    }

    // ≥3 security → gain 2 memory (no recovery branch).
    #[test]
    fn gains_two_memory_at_three_or_more_security() {
        let c = digivolve_into(3, 5, false);
        assert_eq!(crate::memory_from(&c, 0), 2, "5 − 5 (digivolve) + 2 memory");
        assert_eq!(c.players[0].security.len(), 3, "no recovery at ≥3 security");
    }

    // ≤2 security → optional ＜Recovery＞ up to 3; NO memory gain (Q1571).
    #[test]
    fn recovers_up_to_three_and_no_memory_gain() {
        let c = digivolve_into(1, 5, true);
        assert_eq!(c.players[0].security.len(), 3, "recovered 1 → 3 security");
        assert_eq!(crate::memory_from(&c, 0), 5 - 5, "no 2-memory gain (Q1571)");
    }

    // ≤2 security, declined recovery → nothing happens (still no memory).
    #[test]
    fn declined_recovery_does_nothing() {
        let c = digivolve_into(2, 5, false);
        assert_eq!(c.players[0].security.len(), 2, "declined → no recovery");
        assert_eq!(crate::memory_from(&c, 0), 5 - 5, "no memory gain");
    }

    // box 2: ＜Security Attack +1＞ on your turn while you have ≥3 security; off below 3 / on opp turn.
    #[test]
    fn security_attack_persistent() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 5;
        g.players[0].battle.push(inst(1, &["BT7-041"]));
        g.players[0].security = vec!["T-FILL".into(); 3];
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "≥3 security → +1"
        );
        g.players[0].security = vec!["T-FILL".into(); 2];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "2 security → off"
        );
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.turn = 1; // opponent's turn
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Your Turn] gate: off on the opponent's turn"
        );
    }
}
