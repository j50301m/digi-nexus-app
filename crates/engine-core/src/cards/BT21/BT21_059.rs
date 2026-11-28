//! BT21-059 Timemon（タイムモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Sup./Appmon / Tool / [Time Slip].
//! Digivolve: 黒 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Watchmon] & [Savemon] & [Calendamon]: Cost 0 (If 2
//!     such cards are linked together, stack the link card on top and digivolve.)
//!   ＜Blocker＞
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, ＜De-Digivolve 1＞ 1 of your opponent's
//!     Digimon.
//!   [Link DP] +3000 DP
//! [Link Effect]
//!   ＜Link＞ [Appmon] trait: Cost 2
//!   [When Linking] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//! (no official Q&A)
//!
//! - `[App Fusion]` (§8-4): 3 named materials → every ordered link-card/source pair (any 2 distinct,
//!   Q4527 for the 3-named shape) = 6 `AppFusionReq` lines, cost 0.
//!
//! References: Q4528.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_059::DEDIGIV_PICK;

/// `[Link Effect] [When Linking]`: ＜De-Digivolve 1＞ 1 opponent Digimon (forced pick when one exists).
fn when_linking_dedigivolve(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DEDIGIV_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::DeDigivolve {
                iid: t.clone(),
                max: 1,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// N7 `[Your Turn][Once Per Turn]` "when THIS Digimon (the host) gets linked, ＜De-Digivolve 1＞ 1 opp".
fn when_linked_dedigivolve(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    when_linking_dedigivolve(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "BT21-059",
    name: "タイムモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::TIME_SLIP],
    attribute: Attribute::Tool,
    form: Form::AppSuper,
    // §8-4: "[Watchmon] & [Savemon] & [Calendamon]: Cost 0" — every ordered link-card/source pair of
    // the three materials (any 2 distinct, Q4527).
    app_fusion: &[
        AppFusionReq {
            link_card: "セーブモン",
            from_name: "ウォッチモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "カレンダモン",
            from_name: "ウォッチモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ウォッチモン",
            from_name: "セーブモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "カレンダモン",
            from_name: "セーブモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ウォッチモン",
            from_name: "カレンダモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "セーブモン",
            from_name: "カレンダモン",
            cost: 0,
        },
    ],
    link_dp: 3000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、相手のデジモン1体を≪退化1≫。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，將對方1隻數碼寶貝《退化1》。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[0],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【リンク時】相手のデジモン1体を≪退化1≫。",
                "【連線時】將對方1隻數碼寶貝《退化1》。",
                "【链接时】将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q4527: exactly the 6 ordered pairs of the 3 distinct materials, all cost 0.
    #[test]
    fn app_fusion_six_combinations() {
        assert_eq!(CARD.app_fusion.len(), 6);
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.link_card, r.from_name))
            .collect();
        for a in ["ウォッチモン", "セーブモン", "カレンダモン"] {
            for b in ["ウォッチモン", "セーブモン", "カレンダモン"] {
                assert_eq!(
                    pairs.contains(&(a, b)),
                    a != b,
                    "ordered distinct pair only: {a} & {b}"
                );
            }
        }
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    #[test]
    fn base_dp_does_not_include_link_bonus() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-059"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "base DP on top");
    }

    static LINKER: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Link Effect] [When Linking]: Timemon (as the LINK CARD) linking into a host → ＜De-Digivolve 1＞
    // 1 opponent Digimon (peels its top) — the effect index [0] slot, distinct from N7's host-side box.
    #[test]
    fn timemon_linking_dedigivolves_opponent() {
        static HOST59: CardDef = CardDef {
            number: "T-H59",
            name: "Host59mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST59, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H59"])); // an [Appmon] host
        g.players[0].hand = vec!["BT21-059".into()]; // Timemon as the link card
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // Lv.3 base + Lv.4 top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives at Lv.3");
        assert_eq!(
            opp.stack(),
            vec!["T-OB"],
            "＜De-Digivolve 1＞ peeled the Lv.4 top when Timemon linked in"
        );
    }

    // N7: a card linked ONTO Timemon (host) → ＜De-Digivolve 1＞ 1 opponent Digimon (peels its top).
    #[test]
    fn linked_host_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &LINKER, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-059"])); // Timemon host
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[0].deck = vec!["T-LINK".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // Lv.3 base + Lv.4 top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives at Lv.3");
        assert_eq!(
            opp.stack(),
            vec!["T-OB"],
            "＜De-Digivolve 1＞ peeled the Lv.4 top when Timemon got linked"
        );
    }
}
