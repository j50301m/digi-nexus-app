//! BT12-078 Wizardmon (X Antibody)（ウィザーモンX抗体） — Digimon / Purple / Lv.4 / DP 6000 / play 6
//! digivolve: Purple Lv.3: cost 2 · [Special Digivolution Condition] [Digivolve] 0 from [Wizardmon]
//! Form: Champion · Attribute: Data · Traits: [Wizard]/[X-Antibody]
//! [Effect] [When Digivolving] Trash the top 2 cards of your deck. If [Wizardmon] or [X Antibody] is in
//!          this Digimon's digivolution cards, it gains ＜Blocker＞ until the end of your opponent's
//!          turn instead.
//! [Inherited] [When Attacking][Once Per Turn] Trash the top 2 cards of your deck.
//! [Security] (none)
//! Q&A: Q2215 — if [Wizardmon]/[X Antibody] is in the digivolution cards, you gain ＜Blocker＞ INSTEAD;
//!      you CANNOT also mill 2 (the "instead" replaces the mill entirely).
//!
//! - `[When Digivolving]`: read the under-cards — if any card's NAME is [Wizardmon] OR [X Antibody]
//!   (a name check, like BT11-058; the [X-Antibody] TRAIT does NOT satisfy it), grant SELF ＜Blocker＞
//!   until opponent's turn end INSTEAD of milling; otherwise mill 2.
//!
//! - inherited `[When Attacking][OPT]` mill 2.

use crate::card_query::catalog::bt12_078 as query;
use crate::cards::prelude::*;

/// Whether the field instance `iid` has an under-card whose NAME is [Wizardmon] or [X Antibody] (the
/// NAME [X Antibody] = the X-Antibody Option, NOT the [X-Antibody] trait — cf. BT11-058).
fn qualifying_under_card(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry).any(|(_, d)| {
        query::NAME_EXACT_WIZARDMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if qualifying_under_card(ctx, me.clone()) {
        // Q2215: gain ＜Blocker＞ INSTEAD (no mill).
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        }]))
    } else {
        Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 2,
        }]))
    }
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-078",
    name: "ウィザーモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Wizardmon] (bare name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ウィザーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Trash the top 2 cards of your deck.",
                "【アタック時】[ターンに1回]自分のデッキの上から2枚破棄する。",
                "【攻擊時】［每回合1次］從我方卡組最上面廢除2張卡片。",
                "【攻击时】[每回合1次]丢弃我方卡组最上方的2张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the top 2 cards of your deck. If [Wizardmon] or [X Antibody] is in this Digimon's digivolution cards, it gains ＜Blocker＞ until the end of your opponent's turn instead.",
                "【進化時】自分のデッキの上から2枚破棄する。このデジモンの進化元に「ウィザーモン」か「X抗体」があるとき、代わりに次の相手のターン終了まで、このデジモンは≪ブロッカー≫を得る。",
                "【進化時】從我方卡組最上面廢除2張卡片。此數碼寶貝的進化元中有「巫師獸」或「X抗體」時，則替換成在下一個對方回合結束前，此數碼寶貝獲得《格擋》。",
                "【进化时】丢弃我方卡组最上方的2张卡牌。当此数码宝贝的进化源中存在“巫师兽”或“X抗体”时，则效果改为直到下个对方的回合结束为止，此数码宝贝获得《阻挡者》效果。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WIZARDMON3: CardDef = CardDef {
        number: "T-WIZ",
        name: "ウィザーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-P3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn special_digivolve_and_xantibody_trait() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ウィザーモン") && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [When Digivolving] from [Wizardmon] → a [Wizardmon] under-card → ＜Blocker＞ INSTEAD (no mill).
    #[test]
    fn when_digivolving_from_wizardmon_gains_blocker_no_mill() {
        let reg = Registry::new(vec![&CARD, &WIZARDMON3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-WIZ"])); // Wizardmon Lv.3 source → under-card
        g.players[0].hand = vec!["BT12-078".into()];
        g.players[0].deck = vec!["D1".into(), "D2".into(), "D3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // T-WIZ matches both digivolve lines (Purple Lv.3 cost 2 / from [Wizardmon] cost 0)
                // → the engine asks which cost line; pick line 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞ instead"
        );
        // Q2215: NO mill happened (deck only lost the §8-1-3 digivolve draw of 1, not +2 trash).
        assert!(
            c.players[0].trash.is_empty(),
            "no mill when gaining ＜Blocker＞ instead"
        );
    }

    // [When Digivolving] without a qualifying under-card → mill 2.
    #[test]
    fn when_digivolving_no_qualifier_mills_2() {
        let reg = Registry::new(vec![&CARD, &PLAIN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT12-078".into()];
        g.players[0].deck = vec!["D1".into(), "D2".into(), "D3".into(), "D4".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Blocker),
            "no ＜Blocker＞"
        );
        assert_eq!(c.players[0].trash.len(), 2, "milled 2");
    }

    // Inherited [When Attacking][OPT] mills 2.
    #[test]
    fn inherited_when_attacking_mills_2() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-078", "T-FOE"]));
        g.players[0].deck = vec!["M1".into(), "M2".into(), "M3".into()];
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .filter(|x| x.starts_with('M'))
                .count(),
            2,
            "milled 2"
        );
    }
}
