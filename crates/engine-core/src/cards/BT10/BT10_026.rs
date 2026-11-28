//! BT10-026 DeckerGreymon（デッカーグレイモン） — Blue Digimon, Lv.5, DP 10000, play cost 9, Ultimate, Virus,
//! [Enhancement]/[Blue Flare].
//! Digivolve: Blue Lv.4: Cost 4 / Blue Lv.5: Cost 2.
//! Effect: ＜Armor Purge＞
//!         [On Play][When Digivolving] You may place 1 Digimon card with [Blue Flare] in its traits
//!           from your hand or from under one of your Tamers under this Digimon as its bottom
//!           digivolution card. Then, if [Deckerdramon] is in this Digimon's digivolution cards, 1 of
//!           your opponent's Digimon can't attack or block until the end of your opponent's turn.
//! Special Play Condition: DigiXros -2: [MetalGreymon] × [Deckerdramon]
//! Inherited: (none)
//! Security: (none)
//!
//! - digivolve: TWO mono-blue lines — Blue Lv.4 cost 4 AND Blue Lv.5 cost 2 (a cheaper Lv.5 line, so
//!   both are real choices).
//!
//! - DigiXros -2: two name slots [MetalGreymon] × [Deckerdramon] (each max 1, §7-2 cost −2 per card).
//!
//! References: §16-19.

use crate::card_query::catalog::bt10_026 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_026::PLACE_GATE;
use crate::decision::prompt::catalog::bt10_026::PLACE_PICK;
use crate::decision::prompt::catalog::bt10_026::RESTRICT_PICK;

fn has_blue_flare(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt10_026::TRAIT_EXACT_1.matches(&d)
}

/// Whether [Deckerdramon] is among the host's actual digivolution cards.
fn has_deckerdramon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_DECKERDRAMON.matches(&d))
    })
}

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let ops = gated_place_under_as_digivolution(ctx, me, has_blue_flare, &PLACE_GATE, &PLACE_PICK)?;
    if ops.is_empty() {
        return restrict_from_actual_stack(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        restrict_from_actual_stack(ctx)
    }))
}

fn restrict_from_actual_stack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    if has_deckerdramon_under(ctx, me)
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
    {
        let dur = until_their_turn_end(ctx);
        ops.push(Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Attack,
            duration: dur.clone(),
        });
        ops.push(Op::Restrict {
            iid: target,
            restriction: Restriction::Block,
            duration: dur,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-026",
    name: "デッカーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ENHANCEMENT, crate::TypeTrait::BLUE_FLARE],
    properties: &[Property::ArmorPurge],
    // DigiXros -2: [MetalGreymon] × [Deckerdramon] — two named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["メタルグレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["デッカードラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] You may place 1 Digimon card with [Blue Flare] in its traits from your hand or from under one of your Tamers under this Digimon as its bottom digivolution card. Then, if [Deckerdramon] is in this Digimon's digivolution cards, 1 of your opponent's Digimon can't attack or block until the end of your opponent's turn.",
            "【登場時】【進化時】自分の手札かテイマーの下から、特徴に「ブルーフレア」を持つデジモンカード1枚をこのデジモンの進化元の下に置ける。その後、このデジモンの進化元に「デッカードラモン」があるとき、次の相手のターン終了まで、相手のデジモン1体はアタックとブロックができない。",
            "【登場時】【進化時】從我方手牌中或馴獸師下面，可將1張擁有「Blue Flare」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面。之後，此數碼寶貝的進化元中有「戰艦龍獸」時，在下一個對方回合結束前，對方1隻數碼寶貝不能攻擊和格擋。",
            "【登场时】【进化时】可以从我方手牌或驯兽师的下方，将1张拥有“蓝色闪耀”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。此后，当此数码宝贝的进化源中存在“甲板龙兽”时，直到下个对方的回合结束为止，对方的1只数码宝贝无法进行攻击和阻挡。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static DECKER_BF: CardDef = CardDef {
        number: "T-DK",
        name: "デッカードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static PLAIN_BF: CardDef = CardDef {
        number: "T-PBF",
        name: "PlainBlueFlare",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place a [Deckerdramon] [Blue Flare] under this → then restrict 1 opponent.
    #[test]
    fn places_deckerdramon_then_restricts() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &DECKER_BF, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"])); // digivolve source
        g.players[0].hand = vec!["BT10-026".into(), "T-DK".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Deckerdramon placed under DeckerGreymon (iid 1).
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert!(
            me.stack().iter().any(|x| x == "T-DK"),
            "Deckerdramon placed under"
        );
        // The opponent was restricted.
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "restricted attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "restricted block"
        );
    }

    // [On Play] (a direct play from hand, not a digivolution): place a [Deckerdramon] [Blue Flare]
    // under this → then restrict 1 opponent, exercising effects[0] specifically.
    #[test]
    fn on_play_from_hand_places_deckerdramon_then_restricts() {
        let reg = Registry::new(vec![&CARD, &DECKER_BF, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT10-026".into(), "T-DK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-026"))
            .expect("on field");
        assert!(
            me.stack().iter().any(|x| x == "T-DK"),
            "Deckerdramon placed under via the direct-play [On Play] box"
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "restricted attack"
        );
    }

    // M9d: the place source may be a [Blue Flare] [Deckerdramon] stored UNDER one of your Tamers.
    #[test]
    fn places_under_tamer_deckerdramon_then_restricts() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &DECKER_BF, &TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"])); // digivolve source
        g.players[0].battle.push(inst(2, &["T-DK", "T-TAM"])); // Deckerdramon stored under a Tamer
        g.players[0].hand = vec!["BT10-026".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-DK"),
            "under-Tamer Deckerdramon placed at bottom"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("Tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TAM".to_string()],
            "stored card removed from under the Tamer"
        );
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "restricted attack"
        );
    }

    // [When Digivolving]: placing a non-Deckerdramon [Blue Flare] → no restriction (no Deckerdramon).
    #[test]
    fn places_plain_blue_flare_no_restriction() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &PLAIN_BF, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["BT10-026".into(), "T-PBF".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "no restriction without [Deckerdramon] under"
        );
    }

    // DigiXros [MetalGreymon] × [Deckerdramon]: cost 9 − 2×2 = 5. (The placed Deckerdramon material is
    // under the card, so the [On Play] then sees it and restricts an opponent.)
    #[test]
    fn digixros_reduces_cost() {
        static METAL: CardDef = CardDef {
            number: "T-MG",
            name: "メタルグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static DECKER: CardDef = CardDef {
            number: "T-DK2",
            name: "デッカードラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &METAL, &DECKER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        // DeckerGreymon hand idx 0, MetalGreymon hand idx 1, Deckerdramon on the field (iid 1).
        g.players[0].hand = vec!["BT10-026".into(), "T-MG".into()];
        g.players[0].battle.push(inst(1, &["T-DK2"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Battle(1),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // Cost 9 − 2 materials × 2 = 5 paid.
        assert_eq!(
            before - e.committed().memory,
            5,
            "DigiXros -2 per material: 9 − 4 = 5"
        );
    }
}
