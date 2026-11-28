//! EX12-034 Erlangmon（イーランモン） — Digimon / Blue·Black / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Shaman]/[Saneiketsu]/[Tentei Hachibushu]/[Shambala]/[SW].
//! Digivolve (standard): Blue·Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Shambala] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] You may play 1 [Kotenken] Token. (Digimon/Black/9000 DP/
//!     ＜Blocker＞)
//!   [All Turns] [Once Per Turn] When any of your Digimon are played, return 1 of your
//!     opponent's lowest level Digimon to the bottom of the deck.
//!   [All Turns] [Once Per Turn] When any of your Digimon would leave the battle area, you may
//!     play 1 level 5 or lower [SW] trait card from your hand or this Digimon's digivolution
//!     cards without paying the cost.
//! [Inherited] / [Security] (none)
//!
//! References: Q6775, Q6776, Q6777, Q6778, §15-4, §17, §7-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_034::PLAY_GATE;
use crate::decision::prompt::catalog::ex12_034::PLAY_PICK;
use crate::decision::prompt::catalog::ex12_034::RETURN_PICK;
use crate::decision::prompt::catalog::ex12_034::TOKEN_GATE;

/// "1 level 5 or lower [SW] trait card" — a Digimon card with a printed level ≤ 5 and the [SW]
/// trait (a levelless card never satisfies a level bound; a Digi-Egg can't be played).
fn sw_le5_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::ex12_034::TRAIT_EXACT_1.matches(&d)
}

/// box1 `[On Play]`/`[When Digivolving]`: you may play 1 [Kotenken] Token.
fn may_play_token(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "EX12-Kotenken".into(),
        count: 1,
    }]))
}

/// box2 `[All Turns][OPT]`: when any of YOUR Digimon are played (own play included, Q6775),
/// return 1 opponent lowest-level Digimon to the deck bottom (mandatory).
fn on_your_digimon_played(ctx: &Ctx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    // Ruling 57 invariant A (§2-9-2 / Q2807 / Q3796): a LEVEL-LESS Digimon has no level, so it
    // neither sets nor ties the extreme (it used to enter the comparison at 0 and win every time).
    let min = CardNumber::lowest(ids.iter().map(|i| ctx.level(i)));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    }
    let tied: Vec<Iid> = ids.into_iter().filter(|i| ctx.level(i) == min).collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(tied, 1, 1, &RETURN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid,
        top: false,
    }]))
}

/// box3 `[All Turns][OPT]`: when any of your Digimon would leave, you may play 1 Lv.≤5 [SW]
/// card from your hand or this Digimon's digivolution cards for free. NON-preventing: the ops
/// run and the leave proceeds (both the observer poll and the EX10-052 self arm).
fn would_leave_play_sw(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        (true)
            && m.facts
                .as_ref()
                .is_some_and(|d| d.owner == ctx.controller && (d.is_digimon))
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut sources = Vec::new();
    for (index, card) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(card).is_some_and(sw_le5_digimon) {
            sources.push(SelectionSource::Hand(index));
        }
    }
    if let Some(instance) = ctx.game.instance(&me) {
        for (position, def) in instance.under_cards(ctx.registry) {
            if sw_le5_digimon(def) {
                sources.push(SelectionSource::Under {
                    host: me.clone(),
                    position,
                });
            }
        }
    }
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.choose_card_sources_prompt(&sources, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match selected {
            SelectedSource::Hand(index) => Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            SelectedSource::Under(card) => Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },
            SelectedSource::Trash(_) | SelectedSource::Link { .. } => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-034",
    name: "イーランモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::SANEIKETSU,
        crate::TypeTrait::TENTEI_HACHIBUSHU,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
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
                "[On Play] [When Digivolving] You may play 1 [Kotenken] Token. (Digimon/Black/9000 DP/＜Blocker＞)",
                "【登場時】【進化時】「コウテンケン」（デジモン・黒・DP9000・≪ブロッカー≫）トークン1体を登場できる。",
                "【登場時】【進化時】1隻「哮天犬」（數碼寶貝・黑・DP9000・《格擋》）的指示物可以登場。",
                "【登场时】【进化时】可以登场1只“哮天犬”（数码宝贝·黑色·DP9000·《阻挡者》）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon are played, return 1 of your opponent's lowest level Digimon to the bottom of the deck.",
                "【お互いのターン】[ターン1回]自分のデジモンが登場したとき、最もLv.の低い相手のデジモン1体をデッキの下に戻す。",
                "【雙方回合】［每回合1次］我方數碼寶貝登場時，將對方1隻Lv.最低的數碼寶貝放回卡組下面。",
                "【双方的回合】[每回合1次]当我方的数码宝贝登场时，将对方1只Lv.数值最低的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon would leave the battle area, you may play 1 level 5 or lower [SW] trait card from your hand or this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】[ターン1回]自分のデジモンがバトルエリアを離れるとき、自分の手札かこのデジモンの進化元から、特徴「SW」を持つLv.5以下のカード1枚をコストを支払わず登場できる。",
                "【雙方回合】［每回合1次］我方的數碼寶貝即將離開戰鬥區時，從我方手牌中或從此數碼寶貝的進化元中，1張擁有「SW」特徵Lv.5以下的卡片不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方的数码宝贝将要离开战斗区时，可以从我方手牌中或此数码宝贝的进化源中，不支付费用登场1张拥有“SW”特征且等级不高于Lv.5的卡牌。",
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
                run: |ctx| may_play_token(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_play_token(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_your_digimon_played(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_leave_play_sw(ctx),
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

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    // A local double of the real token file (same registry key), the ST19-12 test pattern.
    static KOTENKEN: CardDef = CardDef {
        number: "EX12-Kotenken",
        name: "コウテンケン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        dp: CardNumber::new(9000),
        properties: &[Property::Blocker],
        token: true,
        ..CardDef::EMPTY
    };
    static SHAM5: CardDef = CardDef {
        number: "T-SHAM5",
        name: "T-SHAM5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::SHAMBALA],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL34",
        name: "T-SMALL34",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "T-OPP3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "T-OPP5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SW4: CardDef = CardDef {
        number: "T-SW4",
        name: "T-SW4",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's battle iid 2 (an opponent effect from p0's view).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL34",
        name: "T-OPPDEL34",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // Same, but deletes Erlangmon itself (iid 1) — the self-leave path.
    static SELF_TARGET_DELETER: CardDef = CardDef {
        number: "T-SELFDEL34",
        name: "T-SELFDEL34",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &KOTENKEN,
            &SHAM5,
            &SMALL,
            &OPP3,
            &OPP5,
            &SW4,
            &OPP_DELETER,
            &SELF_TARGET_DELETER,
        ])
    }

    // [When Digivolving] (the [Shambala] SDC line): the gated token play — a fresh [Kotenken]
    // enters the battle area. (Empty opposing board keeps box2's token-play trigger silent.)
    #[test]
    fn digivolving_plays_the_kotenken_token() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-SHAM5"]));
        g.players[0].hand = vec!["EX12-034".into()];
        g.players[0].deck = vec!["T-SMALL34".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the token gate pauses");
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3 - 3, "the [Shambala] SDC line costs 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("EX12-Kotenken")),
            "the [Kotenken] Token was played"
        );
    }

    // Box coverage: [On Play] (effect[0]) — same gated token-play handler as
    // [When Digivolving], driven from the hard play instead.
    #[test]
    fn on_play_plays_the_kotenken_token() {
        let reg = registry();
        let mut g = game();
        g.memory = 12;
        g.players[0].hand = vec!["EX12-034".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the token gate pauses");
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 12 - 12, "hard play paid 12");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("EX12-Kotenken")),
            "the [Kotenken] Token was played"
        );
    }

    // box2: playing another of your Digimon returns the opponent's UNIQUE lowest-level Digimon
    // to the deck bottom (forced pick), leaving the higher-level one alone.
    #[test]
    fn your_play_returns_opponent_lowest_level_to_deck_bottom() {
        let reg = registry();
        let mut g = game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX12-034"]));
        g.players[0].hand = vec!["T-SMALL34".into()];
        g.players[1].battle = vec![inst(10, &["T-OPP3"]), inst(11, &["T-OPP5"])];
        let mut e = Engine::new(g, &reg);
        // The unique lowest (Lv.3) is a forced pick — the play resolves without a pause.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 4 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-level Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|s| s.as_str()),
            Some("T-OPP3"),
            "…to the BOTTOM of its owner's deck"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 was never a candidate"
        );
    }

    // box3, observer path: an opponent effect deletes ANOTHER of your Digimon → you may play a
    // Lv.≤5 [SW] card from your HAND for free; the leaver still leaves (non-preventing).
    #[test]
    fn would_leave_plays_sw_from_hand_and_leave_proceeds() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0].battle = vec![inst(1, &["EX12-034"]), inst(2, &["T-SMALL34"])];
        g.players[0].hand = vec!["T-SW4".into()];
        g.players[1].battle.push(inst(10, &["T-OPPDEL34"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 10 });
        assert_eq!(r, StepResult::AwaitDecision, "the play gate pauses");
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the leave PROCEEDED (box3 never prevents)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-SW4")),
            "the [SW] card was played from the hand for free"
        );
        assert!(c.players[0].hand.is_empty());
    }

    // box3, self path (the EX10-052 Ops-and-continue arm): Erlangmon ITSELF would leave → play
    // an [SW] card from its OWN digivolution cards; Erlangmon still leaves.
    #[test]
    fn own_leave_plays_sw_from_its_digivolution_cards() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["T-SW4", "EX12-034"]));
        g.players[1].battle.push(inst(10, &["T-SELFDEL34"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 10 });
        assert_eq!(r, StepResult::AwaitDecision, "the play gate pauses");
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        if r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Erlangmon still left (non-preventing)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-SW4")),
            "the under-card was played as a new Digimon before the leave"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "EX12-034"),
            "the deleted top reached the trash"
        );
    }

    #[test]
    fn static_shape() {
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "two colour lines + the Shambala SDC"
        );
        assert_eq!(CARD.play_cost, 12);
        // Level-bound discipline: a levelless [SW] Tamer is NOT a box3 candidate.
        static SW_TAMER: CardDef = CardDef {
            number: "T-SWT",
            name: "T-SWT",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::SW],
            ..CardDef::EMPTY
        };
        assert!(sw_le5_digimon(LiveCard::loose(&SW4)));
        assert!(
            !sw_le5_digimon(LiveCard::loose(&SW_TAMER)),
            "no level → fails 'level 5 or lower'"
        );
    }
}
