//! BT16-027 Imperialdramon: Fighter Mode ACE（インペリアルドラモン：ファイターモードACE） — Digimon / Blue,Green / Lv.6 / DP 13000 / play 8 /
//!   Mega / Free / [Ancient Dragonkin].
//! Digivolve: Blue,Green Lv.5: Cost 5 (a 2-color card = two single-color OR lines).
//! Special Digivolution Condition: [Digivolve] [Imperialdramon: Dragon Mode]: Cost 2.
//! Effect: {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card
//!           without paying the cost.)
//!         [On Play] [When Digivolving] Return 1 of your opponent's Digimon with as many or fewer
//!           digivolution cards as this Digimon to the bottom of the deck.
//!         [End of Attack] [Once Per Turn] Unsuspend this Digimon. Then, if [Imperialdramon: Dragon
//!           Mode] is in this Digimon's digivolution cards, return 1 of your opponent's suspended
//!           Digimon to the bottom of the deck.
//!         [Special Rule] ＜Overflow (-4)＞.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26): blast a legal source into THIS ACE free.
//!
//! - effect[3] `[End of Attack][Once Per Turn]`: unsuspend THIS Digimon. THEN, if a card NAMED
//!   [Imperialdramon: Dragon Mode] is in its digivolution cards, return 1 of the opponent's SUSPENDED
//!   Digimon to the deck bottom.
//!
//! References: §2-3-1-4, §4-19.

use crate::card_query::catalog::bt16_027 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_027::RETURN_PICK;
use crate::decision::prompt::catalog::bt16_027::RETURN_SUSPENDED_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT16-027");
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

/// `[On Play]`/`[When Digivolving]`: return 1 opponent Digimon whose digivolution-card count ≤ this
/// Digimon's, to the deck bottom.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let my_dv = digivolution_card_count(ctx.game, me);
    let cap = u8::try_from(my_dv).unwrap_or(u8::MAX);
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_digivolution_cards(cap),
            false,
            &RETURN_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
            None => Outcome::Nothing,
        },
    )
}

/// Whether `iid` has a card NAMED [Imperialdramon: Dragon Mode] among its digivolution cards.
fn has_dragon_mode_dv_card(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_IMPERIALDRAMON_DRAGON_MODE.matches(&d))
    })
}

/// `[End of Attack][Once Per Turn]`: unsuspend self; then, if [IDM: Dragon Mode] in digivolution
/// cards, return 1 opponent suspended Digimon to the deck bottom.
fn end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me.clone() }],
        move |ctx, _| {
            if has_dragon_mode_dv_card(ctx, me)
                && let Some(iid) = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().suspended(true),
                    false,
                    &RETURN_SUSPENDED_PICK,
                )?
            {
                return Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                    iid,
                    top: false,
                }]));
            }
            Ok(Outcome::Nothing)
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-027",
    name: "インペリアルドラモン：ファイターモードACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Imperialdramon: Dragon Mode]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("インペリアルドラモン：ドラゴンモード"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGONKIN],
    also_named: &["インペリアルドラモン：ファイターモード"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手札］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手札］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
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
                "[On Play] [When Digivolving] Return 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck.",
                "【登場時】【進化時】進化元の枚数がこのデジモン以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】將對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】将对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] Unsuspend this Digimon. Then, if [Imperialdramon: Dragon Mode] is in this Digimon's digivolution cards, return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【アタック終了時】[ターンに1回]このデジモンをアクティブにする。その後、このデジモンの進化元に「インペリアルドラモン：ドラゴンモード」があるなら、レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【攻擊結束時】［每回合1次］將此數碼寶貝置為活動狀態。之後，若此數碼寶貝的進化元中有「帝皇龍甲獸：龍型態」，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【攻击结束时】[每回合1次]将此数码宝贝转换为活跃状态。此后，若此数码宝贝的进化源中存在“帝皇龙甲兽：龙形态”，则将对方1只休息状态的数码宝贝放回到其卡组最下方。",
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
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DRAGON_MODE: CardDef = CardDef {
        number: "T-IDM",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn icons_and_ace_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-027"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(crate::test_name_is(
            &CARD,
            "インペリアルドラモン：ファイターモード"
        ));
    }

    // [When Digivolving]: digivolve onto an IDM:Dragon Mode base (so IDM-FM has 1 dv-card). Return 1
    // opponent with ≤1 dv cards to deck bottom (the 0-dv one), leaving the 2-dv one.
    #[test]
    fn digivolving_returns_le_self_dv_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &DRAGON_MODE, &LV4, &LV5, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-IDM"], false)); // Dragon Mode base → IDM-FM has 1 dv-card
        g.players[0].hand = vec!["BT16-027".into()];
        g.players[0].deck = vec!["T-LV5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-LV4"], false)); // 0 dv-cards (≤1)
        g.players[1]
            .battle
            .push(inst(11, &["T-LV3", "T-LV4", "T-LV5"], false)); // 2 dv-cards (>1)
        let mut e = Engine::new(g, &reg);
        // The IDM-FM special line digivolves from [Imperialdramon: Dragon Mode]: Cost 2.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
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
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤1-dv opponent returned to deck bottom"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 2-dv opponent (>1) survives"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-LV4"),
            "returned card at deck bottom"
        );
    }

    // [End of Attack]: unsuspend self; IDM:Dragon Mode in digivolution cards → return 1 suspended
    // opponent to deck bottom.
    // An inert security Option: no [Security] effect, no battle — the check just trashes it,
    // so the attack no longer wins outright (§1-2 would end the game before [End of Attack]).
    static SEC_INERT_TSEC027: CardDef = CardDef {
        number: "T-SEC027",
        name: "T-SEC027",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    #[test]
    fn end_of_attack_unsuspends_and_returns_suspended() {
        for blocked in [false, true] {
            let reg = Registry::new(vec![&CARD, &DRAGON_MODE, &LV4, &SEC_INERT_TSEC027]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 3;
            g.next_iid = 40;
            // IDM-FM stacked over IDM:Dragon Mode (the dv-card name match), attacks a player.
            g.players[0]
                .battle
                .push(inst(1, &["T-IDM", "BT16-027"], false));
            g.players[1].battle.push(inst(10, &["T-LV4"], true)); // a suspended opponent (return target)
            g.players[1].security = vec!["T-SEC027".into()]; // keep the game undecided
            if blocked {
                g.players[0].battle[0].buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Unsuspend),
                    crate::DurationData::ThisTurn,
                ));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                if e.decision().unwrap().prompt.label.as_ref() == Some(&RETURN_SUSPENDED_PICK) {
                    assert_eq!(e.game().players[0].battle[0].suspended, blocked);
                }
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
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
            // The return resolves whether the preceding Unsuspend succeeded or was blocked.
            let me = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("IDM-FM on field");
            assert_eq!(
                me.suspended, blocked,
                "return is independent of Unsuspend success"
            );
            assert!(
                !c.players[1].battle.iter().any(|i| i.iid == 10),
                "the suspended opponent returned to deck bottom"
            );
        }
    }

    // box0 {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks the player, IDM-FM ACE
    // blast-digivolves out of hand onto a matching source for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LV3]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT16-027".into()];
        g.players[0].security = vec![SecCard::down("T-LV3".into())]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-LV3"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),  // take the blast in the counter window
                Answer::Iids(vec![20]), // the resulting [When Digivolving] return is mandatory
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT16-027"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // box1 [On Play]: playing IDM-FM ACE from hand also returns a ≤ self-dv opponent to deck bottom.
    #[test]
    fn on_play_returns_le_self_dv_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT16-027".into()];
        g.players[1].battle.push(inst(10, &["T-LV4"], false)); // 0 dv-cards (≤ IDM-FM's 0)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤0-dv opponent returned to deck bottom"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-LV4"),
            "returned card at deck bottom"
        );
    }
}
