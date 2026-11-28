//! BT10-041 Sakuyamon: Maid Mode（サクヤモン：巫女モード） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega, [Shaman],
//! Data.
//! Digivolve: Yellow Lv.5: Cost 3 / Yellow Lv.6: Cost 2 (two mono-yellow lines).
//! Effect: [When Digivolving] You may use 1 Option card with [Plug-In] in its name or that's yellow and
//!         has a cost of 5 or less from your hand without meeting its color requirements or paying its
//!         cost. Place the Option card used with this effect on top of your security stack face down
//!         instead of placing it in your trash.
//!         [When Attacking] This Digimon may digivolve into a [Sakuyamon] in your hand for a cost of 1,
//!         ignoring its digivolution requirements.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt10_041 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_041::EVO_GATE;
use crate::decision::prompt::catalog::bt10_041::EVO_PICK;
use crate::decision::prompt::catalog::bt10_041::USE_GATE;
use crate::decision::prompt::catalog::bt10_041::USE_PICK;

/// "[Plug-In] in its name OR (yellow AND play cost ≤ 5)" — the M14 compound eligibility.
fn maid_eligible(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && (d.matches_option_name(&query::PRINTED_1)
            || (d.option_has_color(Color::Yellow)
                && ctx
                    .option_use_cost(ctx.controller, CardZone::Hand, &d)
                    .matches(|cost| cost <= 5)))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "from your hand … without meeting its colour requirements" — the §4-22 colour gate is WAIVED
    // by this effect (op `waive_color`), so candidates are filtered ONLY by eligibility, NOT by
    // `option_usable_free` (which would wrongly exclude a colour-failing eligible Option).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| maid_eligible(ctx, d)))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&USE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx.pick_from_cards_prompt(opts, 1, 1, &USE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_idx, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::UseOptionFree {
            player: p,
            source: OptionUseSource::Hand(hand_idx),
            payment: Payment::WithoutPaying,
            used_to_security: true, // M14: redirect the §9-1-5 trash → face-down on security top
            waive_color: true,      // M13: "without meeting its color requirements"
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The effect waives printed requirements; the shared query still enforces evolution restrictions.
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt10_041::IGNORE_ALL.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| query::NAME_EXACT_SAKUYAMON.matches(&d),
        )
        .into_iter()
        .map(|i| (i, ctx.game.own_hand()[i].clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EVO_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx.pick_from_cards_prompt(opts, 1, 1, &EVO_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::Specified(1), // "for a cost of 1, ignoring its digivolution requirements",
            requirements: crate::effect_evolution::catalog::bt10_041::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-041",
    name: "サクヤモン：巫女モード",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN],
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
                "[When Digivolving] You may use 1 Option card with [Plug-In] in its name or that's yellow and has a cost of 5 or less from your hand without meeting its color requirements or paying its cost. Place the Option card used with this effect on top of your security stack face down instead of placing it in your trash.",
                "【進化時】自分の手札から、名称に「プラグイン」を含むか使用コスト5以下の黄のオプションカード1枚を色条件を無視してコストを支払わずに使用できる。この効果で使用したオプションカードはトラッシュに置く代わりに、自分のセキュリティの上に裏向きで置く。",
                "【進化時】從我方手牌中，1張名稱包含「外掛程式」或消耗值5以下的黃色行動卡可無視顏色條件且不需耗費消耗值即可使用。以此效果使用後的行動卡不要放置在廢卡區，而是背面朝上放置在我方安全區上。",
                "【进化时】可以从我方的手牌中，无视颜色条件且不支付费用使用1张名称中包含“插件”的选项卡牌或费用不高于5的黄色选项卡牌。通过此效果使用的选项卡牌不置于废弃区，改为正面朝下置于我方安防区的最上方。",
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
                "[When Attacking] This Digimon may digivolve into a [Sakuyamon] in your hand for a cost of 1, ignoring its digivolution requirements.",
                "【アタック時】このデジモンは手札の「サクヤモン」に進化条件を無視して1コスト支払って進化できる。",
                "【攻擊時】此數碼寶貝可無視進化條件耗費1消耗值進化為手牌中的「沙古牙獸」。",
                "【攻击时】此数码宝贝可以无视进化条件，支付1费用进化成手牌中的“咲耶兽”。",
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
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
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
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A red [Plug-In] Option whose [Main] draws 1 — eligible by NAME despite the red colour; the
    // colour requirement is waived and after use it WOULD trash (§9-1-5).
    static PLUGIN: CardDef = CardDef {
        number: "T-PLUG",
        name: "攻撃プラグインV",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A yellow cost-5 Option (eligible by the colour+cost branch).
    static YELLOW5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow Boost",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A yellow cost-6 Option — NOT eligible (cost > 5, no [Plug-In] name).
    static YELLOW6: CardDef = CardDef {
        number: "T-Y6",
        name: "Yellow Big",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A [Sakuyamon] hand Digimon for the [When Attacking] digivolve.
    static SAKUYAMON: CardDef = CardDef {
        number: "T-SAKU",
        name: "サクヤモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    // [When Digivolving] (M14): use a [Plug-In] Option for free → its [Main] draws, then it goes
    // face-down on TOP of security instead of the trash.
    #[test]
    fn when_digivolving_uses_option_to_security() {
        let reg = Registry::new(vec![&CARD, &SRC5, &PLUGIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        g.players[0].hand = vec!["BT10-041".into(), "T-PLUG".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 + the Option's draw
        let sec_before = g.players[0].security.len();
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PLUG"),
            "the used Option was NOT trashed (M14 redirect)"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the used Option went to security"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-PLUG"),
            "it is on top of the security stack"
        );
    }

    #[test]
    fn current_security_based_cost_controls_the_hand_candidate() {
        let registry = Registry::new(crate::cards::all_cards());
        for security in [3, 4] {
            let mut game = Game::new();
            game.players[0].security = vec![SecCard::down("ST1-03".into()); security];
            let ctx = Ctx::test_new(
                &game,
                &registry,
                None,
                None,
                0,
                crate::LiveEvent::TurnEnded,
                When::Main,
                None,
                None,
                None,
                &[],
                0,
            );
            assert_eq!(
                maid_eligible(&ctx, ctx.registry.get("BT26-097").unwrap()),
                security == 3
            );
        }
    }

    // The eligibility filter: a yellow cost-5 Option IS offered; a yellow cost-6 is NOT.
    #[test]
    fn eligibility_filters_by_name_or_yellow_cost() {
        let game = Game::new();
        let registry = Registry::new(vec![&PLUGIN, &YELLOW5, &YELLOW6]);
        let ctx = Ctx::test_new(
            &game,
            &registry,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            maid_eligible(&ctx, LiveCard::loose(&PLUGIN)),
            "[Plug-In] name (even red)"
        );
        assert!(
            maid_eligible(&ctx, LiveCard::loose(&YELLOW5)),
            "yellow cost 5"
        );
        assert!(
            !maid_eligible(&ctx, LiveCard::loose(&YELLOW6)),
            "yellow cost 6 → not eligible"
        );
    }

    // [When Attacking]: gate yes → digivolve self into the hand [Sakuyamon] for cost 1.
    #[test]
    fn when_attacking_digivolves_into_sakuyamon() {
        let reg = Registry::new(vec![&CARD, &SAKUYAMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        // Maid Mode (iid 1) on the field, a [Sakuyamon] in hand.
        g.players[0].battle = vec![inst(1, &["BT10-041"])];
        g.players[0].hand = vec!["T-SAKU".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw on digivolve
        g.players[1].security = vec!["T-FILL".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let inst1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("self");
        assert_eq!(
            inst1.stack_top().map(String::as_str),
            Some("T-SAKU"),
            "digivolved into the hand [Sakuyamon] (cost 1, requirements ignored)"
        );
    }
}
