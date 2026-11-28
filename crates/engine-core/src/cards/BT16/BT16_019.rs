//! BT16-019 Angemon（エンジェモン） — Digimon / Blue,Yellow / Lv.4 / DP 4000 / play 4 /
//!   digivolve Yellow,Black 3 from Lv.3 (cost 3) / Champion / Vaccine / [Angel].
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Patamon]: Cost 2
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Unsuspend 1 of your level 4 or lower Digimon.
//! [Inherited]
//!   [When Attacking] Trash the top digivolution card of 1 of your opponent's Digimon.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_019::TRASH_DV_PICK;
use crate::decision::prompt::catalog::bt16_019::UNSUSPEND_PICK;

fn unsuspend_le_lv4(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::your_digimon().max_level(4), false, &UNSUSPEND_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }])),
        None => Ok(Outcome::Nothing),
    }
}

/// inherited `[When Attacking]`: trash the top digivolution card of 1 opponent Digimon.
fn inherited_trash_top_dv(ctx: &Ctx) -> RunResult {
    // Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_DV_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashTopDigivolution {
        iid: target,
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-019",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // 2-colour requirement = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Patamon]: Cost 2 (exact name).
        DigivolveReq {
            cost: 2,
            name_exact: Some("パタモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANGEL],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Trash the top digivolution card of 1 of your opponent's Digimon.",
                "【アタック時】相手のデジモン1体の進化元を上から1枚破棄する。",
                "【攻擊時】從最上面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【攻击时】丢弃对方1只数码宝贝最上方的1张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Unsuspend 1 of your level 4 or lower Digimon.",
                "【登場時】【進化時】Lv.4以下の自分のデジモン1体をアクティブにする。",
                "【登場時】【進化時】將我方1隻Lv.4以下的數碼寶貝置為活動狀態。",
                "【登场时】【进化时】将我方1只等级不高于Lv.4的数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_le_lv4(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_le_lv4(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_trash_top_dv(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MY_LV4: CardDef = CardDef {
        number: "T-M4",
        name: "MyLv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static MY_LV5: CardDef = CardDef {
        number: "T-M5",
        name: "MyLv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: unsuspend a ≤Lv4 friendly Digimon; a Lv.5 is not a legal target.
    #[test]
    fn on_play_unsuspends_le_lv4_only() {
        let reg = Registry::new(vec![&CARD, &MY_LV4, &MY_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-019".into()];
        g.players[0].battle.push(inst(2, &["T-M4"], true)); // ≤Lv4 suspended → targetable
        g.players[0].battle.push(inst(3, &["T-M5"], true)); // Lv.5 suspended → not targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Angemon (iid 30, just played, Lv.4) is itself a legal ≤Lv4 friendly target;
                    // the Lv.5 (iid 3) is NOT. Pick the originally-suspended iid 2.
                    assert!(options.contains(&2), "the ≤Lv4 friendly (iid 2) is offered");
                    assert!(!options.contains(&3), "the Lv.5 friendly is NOT offered");
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the ≤Lv4 unsuspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "the Lv.5 stays suspended"
        );
    }

    // inherited [When Attacking]: trash the top digivolution card of an opponent Digimon.
    #[test]
    fn inherited_trashes_top_digivolution() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        // Angemon buried (inherited box live).
        g.players[0]
            .battle
            .push(inst(1, &["BT16-019", "T-CAR"], false));
        g.players[1]
            .battle
            .push(inst(20, &["T-OUND", "T-OTOP"], false)); // 1 digivolution card
        g.players[1].security = vec!["T-OTOP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp on field");
        assert!(
            !opp.stack().iter().any(|x| x == "T-OUND"),
            "the top digivolution card was trashed"
        );
    }

    // box1 [When Digivolving]: digivolving into Angemon also unsuspends a ≤Lv4 friendly Digimon.
    #[test]
    fn when_digivolving_unsuspends_le_lv4() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MY_LV4, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3; // digivolve cost 3
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"], false)); // digivolve target
        g.players[0].battle.push(inst(2, &["T-M4"], true)); // ≤Lv4 suspended → targetable
        g.players[0].hand = vec!["BT16-019".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the ≤Lv4 unsuspended"
        );
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("パタモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 2);
    }
}
