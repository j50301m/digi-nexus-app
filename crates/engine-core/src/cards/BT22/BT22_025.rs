//! BT22-025 UlforceVeedramon ACE（アルフォースブイドラモンACE） — Digimon / Blue / Lv.6 / DP 12000 / play 7 / Mega / Vaccine /
//!   [Holy Warrior]·[Royal Knight]·[CS].
//! Digivolve: Blue Lv.5: Cost 4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)
//!   [On Play] [When Digivolving] Activate 1 of the effects below:
//!     ・Return 1 of your opponent's lowest level Digimon to the bottom of the deck.
//!     ・You may play 1 play cost 4 or lower blue Tamer card from your hand without paying the cost.
//!   [When Attacking] [Once Per Turn] This Digimon may unsuspend.
//!   [Special Rule] ＜Overflow (-4)＞
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_025::MODE_PLAY_TAMER;
use crate::decision::prompt::catalog::bt22_025::MODE_PROMPT;
use crate::decision::prompt::catalog::bt22_025::MODE_RETURN;
use crate::decision::prompt::catalog::bt22_025::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt22_025::RETURN_PICK;
use crate::decision::prompt::catalog::bt22_025::UNSUSPEND_SELF;

/// "a play cost 4 or lower blue Tamer card".
fn blue_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::Blue)
        && d.is_play_cost_at_most(4)
}

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT22-025");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// Mode A: return 1 opponent LOWEST-level Digimon to the deck bottom.
fn mode_return_lowest(ctx: &Ctx) -> RunResult {
    let min_level = CardNumber::lowest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );
    let lvl = min_level;
    if !lvl.exists() {
        return Ok(Outcome::Nothing);
    };
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(lvl).max_level(lvl),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: t,
        top: false,
    }]))
}

/// Mode B: optionally play a play-cost-≤4 blue Tamer from hand for free.
fn mode_play_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], blue_tamer_le4, &PLAY_TAMER_GATE)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if ctx.pick_mode_prompt(&[&MODE_RETURN, &MODE_PLAY_TAMER], &MODE_PROMPT)? == 0 {
        mode_return_lowest(ctx)
    } else {
        mode_play_tamer(ctx)
    }
}

fn when_attacking_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_SELF)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-025",
    name: "アルフォースブイドラモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    // §2-3-1-4: "ACE" is a name suffix, not part of the name.
    also_named: &["アルフォースブイドラモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] This Digimon may unsuspend.",
                "【アタック時】[ターンに1回]このデジモンをアクティブにできる。",
                "【攻擊時】［每回合1次］此數碼寶貝可置為活動狀態。",
                "【攻击时】[每回合1次]可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Activate 1 of the effects below:・Return 1 of your opponent's lowest level Digimon to the bottom of the deck.・You may play 1 play cost 4 or lower blue Tamer card from your hand without paying the cost.",
                "【登場時】【進化時】以下の効果から1つを発揮する。・最もLv.の低い相手のデジモン1体をデッキの下に戻す。・自分の手札から、青の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】發揮以下其中1種効果。・將對方1隻Lv.最低的數碼寶貝放回卡組下面。・從我方手牌中，1張藍色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】发动以下的1个效果。\n·将对方1只Lv.数值最低的数码宝贝放回到其卡组最下方。\n·可以从我方的手牌中，不支付费用登场1张登场费用不高于4的蓝色驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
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
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A plain blue Lv.5 source: matches ONLY the printed blue Lv.5 cost-4 line (no CS ⇒ no cost-3
    // line ⇒ a single forced line, no in-test cost/line choice).
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // {Hand}[Counter] ＜Blast Digivolve＞ (effect index 0): the Counter window on an opponent's
    // attack offers digivolving a field source into this card for free.
    #[test]
    fn counter_blast_digivolves_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0; // p0 is the attacker
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["T-ATK"])); // p0 attacker
        g.players[1].battle.push(inst(2, &["T-S5"])); // p1's blast-digivolve source
        g.players[1].hand = vec!["BT22-025".into()];
        g.players[1].deck = vec!["T-S5".into()]; // §8-1-3 draw on the blast digivolution
        g.players[1].security = vec!["T-S5".into()]; // a security card so attacking the player is legal
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // BT22-025's own [When Digivolving] also fires once blast-digivolved (its
                // mode-A "return the opponent's lowest-level Digimon" targets iid 1, T-ATK) —
                // answer whichever Digimon is actually offered, not a fixed iid.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-025")),
            "the source blast-digivolved into UlforceVeedramon ACE for free"
        );
    }

    #[test]
    fn ace_properties() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(CARD.also_named.contains(&"アルフォースブイドラモン"));
    }

    // [On Play] (effect index 1): playing the card directly also offers mode A/B.
    #[test]
    fn on_play_returns_lowest() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT22-025".into()];
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 (the lowest)
        g.players[1].battle.push(inst(11, &["T-O6"])); // Lv.6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-level Digimon returned to deck"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // [When Attacking][Once Per Turn] (effect index 3): after attacking, this Digimon may
    // unsuspend itself.
    #[test]
    fn when_attacking_may_unsuspend_self() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-025"]));
        g.players[1].security = vec!["T-O4".into()]; // present so attacking is legal
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)], // accept the self-unsuspend
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            host.is_some_and(|i| !i.suspended),
            "the attacker unsuspended itself"
        );
    }

    // [When Digivolving] mode A (only mode available): return the opponent's lowest-level Digimon.
    #[test]
    fn when_digivolving_returns_lowest() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP4, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"])); // blue Lv.5 [CS] source
        g.players[0].hand = vec!["BT22-025".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv.4 (the lowest)
        g.players[1].battle.push(inst(11, &["T-O6"])); // Lv.6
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the lowest level targetable"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-level Digimon returned to deck"
        );
    }

    // [When Digivolving] mode B: play a blue Tamer for free.
    #[test]
    fn when_digivolving_plays_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC5, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT22-025".into(), "T-BT".into()];
        g.players[0].deck = vec!["T-S5".into()];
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BT")),
            "the blue Tamer was played for free"
        );
    }

    #[test]
    fn empty_play_mode_remains_selectable() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 4;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in &mut game.players {
                seat.deck = vec!["ST1-03".into(); 12];
                seat.security = vec![SecCard::down("ST1-03".into()); 2];
            }
            game.players[player].hand = vec!["BT22-025".into()];
            game.players[1 - player]
                .battle
                .push(Instance::new(10, vec!["ST1-03".into()]));
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::PlayFromHand { player, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert!(
                matches!(engine.decision().map(|decision| decision.kind.selection_kind()),
            Some(DecisionKind::ChooseMode { labels, .. }) if labels.len() == 2)
            );
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
            assert_eq!(engine.answer_choice(Answer::Number(1)), StepResult::Idle);
            assert_eq!(restored.answer_choice(Answer::Number(1)), StepResult::Idle);
            assert_eq!(
                serde_json::to_value(restored.committed()).unwrap(),
                serde_json::to_value(engine.committed()).unwrap()
            );
            assert_eq!(crate::memory_from(engine.committed(), player), 3);
            assert!(
                engine.committed().players[1 - player]
                    .battle
                    .iter()
                    .any(|instance| instance.iid == 10)
            );
        }
    }
}
