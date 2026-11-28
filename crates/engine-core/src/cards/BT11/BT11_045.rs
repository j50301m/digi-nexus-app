//! BT11-045 ClavisAngemon（クラヴィスエンジェモン） — Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega, [Virtue], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 4.
//! Effect: [When Digivolving] If you have 5 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the
//!           top card of your deck on top of your security stack.)
//!         [Opponent's Turn] When a card is removed from your security stack, 1 of your opponent's
//!           Digimon gets -4000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2086.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_045::DEBUFF_PICK;

fn when_digivolving_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "If you have 5 or fewer security cards" — read at resolution.
    if ctx.game.security_len(p) > 5 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 1,
    }]))
}

fn opponent_turn_security_removed(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "removed from YOUR security stack".
    if !players.contains(&p) {
        return Ok(Outcome::Nothing);
    }
    // "[Opponent's Turn]" — only on the opponent's turn (an attack on the controller's own turn that
    // somehow removed their security must not fire this; honour the printed scope).
    if ctx.game.turn() == p {
        return Ok(Outcome::Nothing);
    }
    // Q2086: fires per security card checked (one `Event::SecurityRemoved` per removed card). A
    // MANDATORY single pick; -4000 DP for the turn. No opponent Digimon → no-op.
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -4000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-045",
    name: "クラヴィスエンジェモン",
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
    traits: &[crate::TypeTrait::VIRTUE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When a card is removed from your security stack, 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【相手のターン】自分のセキュリティが減ったとき、このターンの間、相手のデジモン1体をDP-4000。",
                "【對方回合】我方安全區卡片減少時，在這個回合，對方1隻數碼寶貝的DP值-4000。",
                "【对方的回合】当我方的安防卡牌减少时，本回合中，对方1只数码宝贝的DP-4000。",
            ),
        },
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
                "[When Digivolving] If you have 5 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【進化時】自分のセキュリティが5枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
                "【進化時】我方的安全區有5張卡片以下時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【进化时】当我方持有的安防卡牌不多于5张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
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
                run: |ctx| when_digivolving_recovery(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| opponent_turn_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An opponent attacker; ＜Security Attack +1＞ given via a buff in one test for the Q2086 case.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: with ≤5 security, ＜Recovery +1 (Deck)＞ places the deck top on security.
    #[test]
    fn when_digivolving_recovery_when_low_security() {
        let reg = Registry::new(vec![&CARD, &Y5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5"], false)); // the source to digivolve onto
        g.players[0].hand = vec!["BT11-045".into()];
        g.players[0].security = vec!["T-FILL".into()]; // 1 ≤ 5
        g.players[0].deck = vec!["T-FILL".into(), "T-Y5".into()]; // top = Y5
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].security.len(),
            before_sec + 1,
            "＜Recovery +1＞ placed the deck top on security"
        );
    }

    // [When Digivolving]: with >5 security, no recovery.
    #[test]
    fn when_digivolving_no_recovery_when_high_security() {
        let reg = Registry::new(vec![&CARD, &Y5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5"], false));
        g.players[0].hand = vec!["BT11-045".into()];
        g.players[0].security = vec!["T-FILL".into(); 6]; // 6 > 5 → no recovery
        g.players[0].deck = vec!["T-FILL".into(), "T-Y5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].security.len(),
            6,
            "no recovery above 5 security"
        );
    }

    // [Opponent's Turn]: when a card is removed from the controller's OWN security (a §13 check during
    // the opponent's attack on the player), an opponent Digimon gets -4000 DP for the turn.
    #[test]
    fn opponent_turn_security_removed_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 50;
        // p0 controls ClavisAngemon (its [Opponent's Turn] reactor) on the field.
        g.players[0].battle.push(inst(1, &["BT11-045"], false));
        // p1 attacks the player → a security card is checked + removed from p0's security.
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        g.players[0].security = vec!["T-FILL".into()]; // one security card to check
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_debuff_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    saw_debuff_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_debuff_pick,
            "the -4000 DP pick was offered when own security was removed"
        );
        // The attacker (8000) got -4000 → 4000 effective for the turn.
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000,
            "opponent Digimon -4000 DP for the turn"
        );
    }
}
