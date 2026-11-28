//! BT10-027 Regalecusmon（レガレクスモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, Virus, [Aquatic].
//! Digivolve: Blue Lv.5: Cost 3.
//! Effect: [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.
//!         [When Attacking] If your opponent has a Digimon with no digivolution cards in play, you may
//!         play 1 level 3 Digimon card and 1 level 4 Digimon card from this Digimon's digivolution
//!         cards without paying their play costs.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1951, §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_027::PLAY_GATE;
use crate::decision::prompt::catalog::bt10_027::PLAY_LV3;
use crate::decision::prompt::catalog::bt10_027::PLAY_LV4;
use crate::decision::prompt::catalog::bt10_027::TRASH_TARGET;

fn when_digivolving_trash(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_TARGET)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: target,
        count: Declared::Fixed(2),
    }]))
}

/// Whether the opponent has a battle-area Digimon with NO digivolution cards (stack height ≤ 1).
fn opponent_has_bare_digimon(ctx: &Ctx) -> bool {
    let opp = 1 - ctx.controller;
    {
        ctx.game.battle(opp).any(|i| {
            ctx.game
                .instance(&i.iid())
                .is_some_and(|r| r.digivolution_len() == 0)
                && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
        })
    }
}

fn when_attacking_play_under(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !opponent_has_bare_digimon(ctx) {
        return Ok(Outcome::Nothing); // gate: "if your opponent has a Digimon with no digivolution cards"
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let cands = |lv: u8| -> Vec<(usize, CardId)> {
        inst.under_cards_with_ids(ctx.registry)
            .filter(|(_, _source_id, d)| {
                d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(lv)
            })
            .map(|(i, source_id, _d)| (i, source_id.to_string()))
            .collect()
    };
    let lv3 = cands(3);
    let lv4 = cands(4);
    // Optional "you may" — skip entirely if there is nothing of either level to play.
    if lv3.is_empty() && lv4.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // Q1951 mandatory-as-possible: play 1 of each level that is present (player picks which).
        let mut indices = Vec::new();
        for (pool, prompt) in [(lv3, &PLAY_LV3), (lv4, &PLAY_LV4)] {
            let locations: Vec<_> = pool
                .iter()
                .map(|&(position, _)| (me.clone(), position))
                .collect();
            indices.extend(ctx.for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(&locations, (1, 1), prompt),
            )?);
        }
        indices.sort_unstable_by_key(|card| std::cmp::Reverse(card.position()));
        let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
            sources: indices
                .into_iter()
                .map(|card| PlaySource::Under { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-027",
    name: "レガレクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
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
                "[When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon.",
                "【進化時】相手のデジモン1体の進化元を下から2枚破棄する。",
                "【進化時】從下面廢除對方1隻數碼寶貝的進化元卡2張。",
                "【进化时】丢弃对方1只数码宝贝最下方的2张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If your opponent has a Digimon with no digivolution cards in play, you may play 1 level 3 Digimon card and 1 level 4 Digimon card from this Digimon's digivolution cards without paying their play costs.",
                "【アタック時】進化元を持たない相手のデジモンがいるとき、このデジモンの進化元から、Lv.3とLv.4のデジモンカード1枚ずつをコストを支払わずに登場できる。",
                "【攻擊時】場上存在對方未持有進化元的數碼寶貝時，從此數碼寶貝的進化元中，Lv.3和Lv.4的數碼寶貝卡各1張不需耗費消耗值即可登場。",
                "【攻击时】当对方场上存在没有进化源的数码宝贝时，可以从此数码宝贝的进化源中，不支付费用登场1张Lv.3的数码宝贝卡牌和1张Lv.4的数码宝贝卡牌。",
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
                run: |ctx| when_digivolving_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_play_under(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BARE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBare",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_U1: CardDef = CardDef {
        number: "T-OU1",
        name: "OppU1",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_U2: CardDef = CardDef {
        number: "T-OU2",
        name: "OppU2",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash the bottom 2 dig cards of a chosen opponent Digimon.
    #[test]
    fn digivolving_trashes_bottom_two_of_opponent() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP_U1, &OPP_U2, &OPP_TOP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["BT10-027".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        // opponent: bottom→top OU1(L4), OU2(L5), OT(L6) — bottom 2 are OU1, OU2.
        g.players[1]
            .battle
            .push(inst(10, &["T-OU1", "T-OU2", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
            .expect("opp still alive");
        assert_eq!(
            opp.stack(),
            vec!["T-OT".to_string()],
            "bottom 2 trashed, top remains"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-OU1"));
        assert!(c.players[1].trash.iter().any(|x| x == "T-OU2"));
    }

    // [When Attacking]: opponent has a bare Digimon → play 1 Lv.3 and 1 Lv.4 from own under-cards.
    #[test]
    fn attacking_plays_lv3_and_lv4_from_under() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4, &BLUE5, &OPP_BARE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // Regalecusmon over LV3 (idx0), LV4 (idx1), BLUE5 (idx2).
        g.players[0]
            .battle
            .push(inst(1, &["T-L3", "T-L4", "T-B5", "BT10-027"]));
        g.players[1].battle.push(inst(10, &["T-OB"])); // bare opponent
        g.players[1].security = vec!["T-FILL".into()];
        let before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle.len(),
            before + 2,
            "both Lv.3 and Lv.4 played as new Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-L3"))
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-L4"))
        );
    }

    // [When Attacking]: no bare opponent Digimon → the gate is never offered.
    #[test]
    fn attacking_no_offer_without_bare_opponent() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV4, &BLUE5, &OPP_U1, &OPP_TOP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-L3", "T-L4", "T-B5", "BT10-027"]));
        g.players[1].battle.push(inst(10, &["T-OU1", "T-OT"])); // has a dig card → not bare
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no play gate without a bare opponent"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().players[0].battle.len(), 1, "nothing played");
    }
}
