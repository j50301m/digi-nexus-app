//! ST21-11 MetalGarurumon ACE（メタルガルルモンACE） — Purple/Blue Digimon, Lv.6, DP 12000, play cost 7, Mega,
//! [Cyborg/ADVENTURE], Data.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[ADVENTURE] trait: Cost 3
//!         {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card
//!           without paying the cost.)
//!         [On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to
//!           the bottom of the deck. For every 2 colors your Tamers have, add 1 to this effect's
//!           level maximum.
//!         [When Attacking] [Once Per Turn] You may play 1 level 4 or lower Digimon card from
//!           your trash without paying the cost.
//!         [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to
//!           an area other than those, lose 4 memory.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26, template ST15-12/ST20-11): pick one
//!   controller Digimon satisfying a printed line (only the COST is waived) and digivolve it into
//!   this card for cost 0.
//!
//! - properties: ＜Blast Digivolve＞ icon + ＜Overflow (-4)＞ (the `[Special Rule]` line is the
//!   Property, not a textual effect; enforced by A4).
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_11::BOUNCE_PROMPT;
use crate::decision::prompt::catalog::st21_11::TRASH_PLAY_GATE;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    // §16-26: a source must meet a printed requirement line (only the cost is waived).
    let sources = ctx.blast_digivolve_sources("ST21-11");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining the sole hand
    // counter declines the counter itself (single-counter collapse, see ST15-12).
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

// [On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the
// bottom of the deck; +1 level maximum per 2 Tamer colours.
fn bounce_low_level(ctx: &Ctx) -> RunResult {
    // Tamer colours ≤ 7 ⇒ /2 ≤ 3, so the u8 cast can't truncate.
    let cap = 4u8.saturating_add(
        (tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true) / 2) as u8,
    );
    Ok(
        // Mandatory single bounce: no candidate at or under the cap ⇒ auto-skip.
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(cap),
            false,
            &BOUNCE_PROMPT,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
            None => Outcome::Nothing,
        },
    )
}

/// "1 level 4 or lower Digimon card" — the trash free-play filter.
fn lv4_or_lower_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
}

// [When Attacking] [Once Per Turn] You may play 1 level 4 or lower Digimon card from your trash
// without paying the cost.
fn when_attacking_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], lv4_or_lower_digimon, &TRASH_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "ST21-11",
    name: "メタルガルルモンACE",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 3,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::ADVENTURE],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "MetalGarurumon" too.
    also_named: &["メタルガルルモン"],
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
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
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
                "[On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck. For every 2 colors your Tamers have, add 1 to this effect's level maximum.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体をデッキの下に戻す。自分のテイマーの色2色ごとに、この効果のLv.上限+1。",
                "【登場時】【進化時】將對方1隻Lv.4以下的數碼寶貝放回卡組下面。我方馴獸師每有2種顏色，此效果的Lv.上限+1。",
                "【登场时】【进化时】将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。我方的驯兽师每有2种颜色，此效果的Lv.上限+1。",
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
                "[When Attacking] [Once Per Turn] You may play 1 level 4 or lower Digimon card from your trash without paying the cost.",
                "【アタック時】[ターンに1回]自分のトラッシュから、Lv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］從我方廢卡區中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌。",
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
                run: |ctx| bounce_low_level(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| bounce_low_level(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking_play_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 with the [ADVENTURE] trait — satisfies MetalGarurumon's printed line.
    static SRC5_ADV: CardDef = CardDef {
        number: "T-SRC5A",
        name: "AdvUltimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LV5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_LV6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TAMER_RY: CardDef = CardDef {
        number: "T-TMRY",
        name: "RedYellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_GB: CardDef = CardDef {
        number: "T-TMGB",
        name: "GreenBlackTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Trash free-play candidates: a Lv.4 (legal) and a Lv.5 (over the cap, never offered).
    static TR4: CardDef = CardDef {
        number: "T-TR4",
        name: "Trash4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TR5: CardDef = CardDef {
        number: "T-TR5",
        name: "Trash5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_and_ace_name_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST21-11"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        // §2-3-1-4 alias: "MetalGarurumon" matches (what ST21-10's grant relies on).
        assert!(crate::test_name_is(&CARD, "メタルガルルモン"));
        assert!(crate::test_name_is(&CARD, "メタルガルルモンACE"));
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack, the defender
    // digivolves their Lv.5 [ADVENTURE] into MetalGarurumon for cost 0; the [When Digivolving]
    // bounce then returns the Lv.4 attacker to the bottom of its owner's deck.
    #[test]
    fn blast_counter_digivolves_then_bounces_the_attacker_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &SRC5_ADV, &ATTACKER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // p0 attacker, Lv.4
        g.players[0].deck = vec!["T-FILL".into()]; // pre-existing deck card (stays the top)
        let mut src = stack_of(2, &["T-SRC5A"]); // suspended so it can be attacked
        src.suspended = true;
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["ST21-11".into()];
        g.players[1].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // Then its ＜Blast Digivolve＞ source pick.
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        let DecisionKind::ChooseMode { labels, .. } = &decision.kind else {
            panic!("expected the printed digivolution conditions");
        };
        let selected = labels
            .iter()
            .position(|label| label.en.contains("ADVENTURE"))
            .expect("the original printed condition is offered");
        let mut r = e.answer_choice(Answer::Number(selected as i32));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // [When Digivolving] bounce: cap 4 (no Tamers) ⇒ the Lv.4 attacker.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the complete counter and attack resolved"
        );
        let c = e.committed();
        let inst = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst.stack(),
            vec!["T-SRC5A", "ST21-11"],
            "blast-digivolved into MetalGarurumon on the [ADVENTURE] line"
        );
        assert!(
            !c.players[1].hand.iter().any(|x| x == "ST21-11"),
            "left the hand"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker was bounced off the field"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-ATK".to_string(), "T-FILL".to_string()],
            "deck-bottom landing: index 0 IS the bottom (draws pop the last element)"
        );
    }

    // Cap arm at 0 Tamer colours: the level maximum stays 4 — a sole Lv.5 opponent is no
    // candidate, so the mandatory bounce silently skips (no decision).
    #[test]
    fn no_tamer_colors_caps_the_bounce_at_level_4() {
        let reg = Registry::new(vec![&CARD, &OPP_LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].hand = vec!["ST21-11".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no candidate at or under Lv.4 ⇒ no decision"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 stayed put"
        );
        assert_eq!(c.memory, 1, "only the play cost 7 was paid");
    }

    // 4 Tamer colours (two dual-colour Tamers) raise the cap to 4 + 4/2 = 6: a Lv.6 opponent
    // becomes a legal bounce target and lands on the BOTTOM of its owner's deck.
    #[test]
    fn four_tamer_colors_raise_the_cap_to_6_and_bounce_a_lv6() {
        let reg = Registry::new(vec![&CARD, &OPP_LV6, &TAMER_RY, &TAMER_GB, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(5, &["T-TMRY"])); // Red+Yellow
        g.players[0].battle.push(stack_of(6, &["T-TMGB"])); // Green+Black → 4 colours
        g.players[0].hand = vec!["ST21-11".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP6"]));
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 was bounced (cap raised to 6)"
        );
        assert_eq!(
            c.players[1].deck,
            vec!["T-OPP6".to_string(), "T-FILL".to_string()],
            "landed on the deck BOTTOM (index 0), under the pre-existing card"
        );
        assert_eq!(c.memory, 1, "only the play cost 7 was paid");
    }

    // [When Attacking][Once Per Turn]: opting in plays a Lv.4 from the trash for free (the Lv.5
    // is never offered); a second attack the same turn (re-armed by unsuspending on a cloned
    // committed state — `used_once` lives in `Game`) does not offer the gate again.
    #[test]
    fn when_attacking_plays_lv4_from_trash_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &TR4, &TR5, &LOW, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["ST21-11"]));
        g.players[0].trash = vec!["T-TR5".into(), "T-TR4".into(), "T-TR4".into()];
        g.players[1].security = vec!["T-LOW".into(), "T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut seen: Vec<&str> = Vec::new();
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    seen.push("gate");
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    seen.push("pick");
                    assert_eq!(
                        options,
                        vec!["T-TR4".to_string(), "T-TR4".to_string()],
                        "only Lv.4-or-lower Digimon cards are offered (the Lv.5 is excluded)"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(seen, vec!["pick"], "one optional selection");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TR4")),
            "the Lv.4 was played from the trash"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-TR5".to_string(), "T-TR4".to_string()],
            "exactly one trash copy was consumed"
        );
        assert_eq!(c.memory, 5, "the play was free and attacking costs nothing");
        // Re-arm and attack again the SAME turn: a Lv.4 candidate remains, but [Once Per Turn]
        // keeps the gate shut.
        let mut g2 = c.clone();
        for inst in &mut g2.players[0].battle {
            inst.suspended = false;
        }
        let mut e2 = Engine::new(g2, &reg);
        let mut r = e2.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut gates = 0;
        while r == StepResult::AwaitDecision {
            let kind = e2
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if e2
                .decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                gates += 1;
                r = e2.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    e2.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e2.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(gates, 0, "[Once Per Turn] — no second free-play offer");
        assert_eq!(
            e2.committed().players[0].trash,
            vec!["T-TR5".to_string(), "T-TR4".to_string()],
            "the remaining trash copy was not played"
        );
    }

    // §4-19 ＜Overflow (-4)＞: leaving the field costs the controller 4 memory.
    #[test]
    fn overflow_loses_4_memory_when_leaving_the_field() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        let mut mg = stack_of(1, &["ST21-11"]);
        mg.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-12000),
            crate::DurationData::ThisTurn, // §17-1-3-1: 0 DP → rule-check deletion (a field leave)
        ));
        g.players[0].battle.push(mg);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalGarurumon left (0 DP)"
        );
        assert_eq!(c.memory, 1, "Overflow(-4): p0 lost 4 memory (5 → 1)");
    }
}
