//! EX9-020 CresGarurumon ACE（クーレスガルルモンACE） — Digimon / Blue・Black / Lv.6 / DP 12000 / play 7 / Mega / Data /
//!   [Beast Knight]/[DM]/[Ver.2].
//! Digivolve (standard): Blue・Black Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[Garurumon] in name or w/[DM] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   ＜Alliance＞ ＜Blocker＞
//!   [On Play] [When Digivolving] Return 1 of your opponent's level 5 or lower Digimon to the bottom of
//!     the deck.
//!   [All Turns] When any of your level 6 Digimon would leave the battle area other than in battle, 2 of
//!     your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] [Your Turn] This Digimon's attack target can't change.
//! [Security] (none)
//! Q&A:
//!   Q4763 — if you activate the [All Turns] effect and DNA digivolve using 2 Digimon INCLUDING the one
//!           that would leave, the DNA-digivolved Digimon does NOT leave the battle area (DNA digivolution
//!           results in a NEW Digimon, considered different from the one that would leave).

use crate::card_query::catalog::ex9_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_020::DNA_GATE;
use crate::decision::prompt::catalog::ex9_020::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex9_020::RETURN_PICK;

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX9-020");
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

/// `[On Play]`/`[When Digivolving]`: return 1 opponent level-5-or-lower Digimon to the deck bottom.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &RETURN_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid,
            top: false,
        }]));
    }
    Ok(Outcome::Nothing)
}

/// A hand card named "Omnimon Alter-S" (alias-aware) that has a `DnaReq` (the DNA target).
fn is_omnimon_alter_s(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && !d.dna().is_empty()
        && query::NAME_EXACT_1.matches(&d)
}

/// `[All Turns]` board-wide leave observer: when any of YOUR level 6 Digimon would leave the battle
/// area OTHER THAN IN BATTLE, 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand.
/// Runs ops only (never prevents — the M7 board sweep discards `Prevent` here).
fn any_lv6_would_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        (!m.battle)
            && m.facts
                .as_ref()
                .is_some_and(|d| d.owner == ctx.controller && (d.is_digimon && d.level() == 6))
    }) {
        return Ok(Outcome::Nothing);
    }
    let yours = ctx.all_digimons(Filter::your_digimon());
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_omnimon_alter_s))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Need ≥2 of your Digimon (the leaver still counts — it hasn't left yet) + a hand target.
    if yours.len() < 2 || hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // A single named target: the first Omnimon Alter-S in hand (copies of one card number are
        // interchangeable for a by-name reference), shown as the
        // preselected sole-option target group of the one DNA window.
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands.first().cloned().into_iter().collect(),
            },
            DnaSourceSlots::pool(yours),
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-020",
    name: "クーレスガルルモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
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
        // [Special Digivolution Condition] Lv.5 w/[Garurumon] in name: Cost 3 (name-contains, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DM] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_KNIGHT,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
    ],
    also_named: &["クーレスガルルモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Overflow(4),
        Property::Alliance,
        Property::Blocker,
    ],
    effect_texts: &[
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
                "[On Play] [When Digivolving] Return 1 of your opponent's level 5 or lower Digimon to the bottom of the deck.",
                "【登場時】【進化時】Lv.5以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】將對方1隻Lv.5以下的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】将对方1只等级不高于Lv.5的数码宝贝放回到其卡组最下方。",
            ),
        },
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
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your level 6 Digimon would leave the battle area other than in battle, 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand.",
                "【お互いのターン】Lv.6の自分のデジモンがバトル以外でバトルエリアを離れるとき、自分のデジモン2体で手札の「オメガモン Alter-S」にジョグレス進化できる。",
                "【雙方回合】我方Lv.6的數碼寶貝因對戰以外的原因離開戰鬥區時，可將我方2隻數碼寶貝合體進化成手牌中的「奧米加獸 Alter-S」。",
                "【双方的回合】当我方的Lv.6数码宝贝因战斗以外的方式将要离开战斗区时，可以将我方2只数码宝贝合步进化成手牌中的“奥米加兽 Alter-S”。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        // [All Turns] board-wide non-preventing leave observer for OTHER instances' leaves.
        Effect::new(
            When::WouldLeaveBoard,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| any_lv6_would_leave(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Two DNA materials (blue Lv.6 + red Lv.6) and a DNA-capable [Omnimon Alter-S] hand card.
    static SRC_BLUE: CardDef = CardDef {
        number: "T-SRCB",
        name: "Srcbluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SRC_RED: CardDef = CardDef {
        number: "T-SRCR",
        name: "Srcredmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OMNI: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン Alter-S",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // A Lv.5 Blue Digimon: satisfies EX9-020's printed Blue Lv.5 line (digivolve target / Blast source).
    static BLUE5: CardDef = CardDef {
        number: "T-BLUE5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // Test-only fixture: an OnPlay that returns 1 of YOUR OWN Digimon to hand — the only way to
    // reach a real, non-battle `Op::ReturnToHand` leave on a friendly Digimon (a Tamer so it never
    // pollutes the `Filter::your_digimon()` DNA-material pool it is used alongside).
    static BOUNCER: CardDef = CardDef {
        number: "T-BOUNCE",
        name: "Bouncemon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(iid),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // Test-only fixture: an OnPlay that DELETES 1 of your own Digimon. A deletion routes its
    // replacement window through `When::WouldBeDeleted`, so the leaver's own `When::WouldLeaveBoard`
    // (effect[3]) is never polled for it — the leave reaches CresGarurumon only through the
    // `When::WouldLeaveSelf` branch (effect[4]). A Tamer, so it stays out of the DNA material pool.
    static SLAYER: CardDef = CardDef {
        number: "T-SLAY",
        name: "Slayermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(iid),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // A big attacker for the battle-leave (negative) test.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: while defending, digivolve the Blue Lv.5 attack TARGET into
    // EX9-020 for free — the transformed target then wins the battle (12000 > 11000) instead of dying.
    #[test]
    fn hand_counter_blasts_the_attacked_target_into_this_card() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &OPP6]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // favours p1 (the attacker's own turn)
        g.next_iid = 60;
        g.players[0].hand = vec!["EX9-020".into()];
        let mut target = inst(1, &["T-BLUE5"]);
        target.suspended = true; // §11-2: only a suspended Digimon may be attacked
        g.players[0].battle.push(target);
        g.players[0].deck = vec!["T-BLUE5".into()]; // the digivolve's §8-1-3 bonus draw
        g.players[1].battle.push(inst(10, &["T-OPP6"])); // 11000 DP attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            },
            // The lone Blast Digivolve source pick (the attacked T-BLUE5 itself); EX9-020's own
            // [When Digivolving] return-to-deck-bottom box then sees only p1's Lv.6 attacker
            // (excluded by max_level(5)) and auto-skips without asking.
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the blast-digivolved target is still on the board");
        assert_eq!(
            me.stack(),
            vec!["T-BLUE5".to_string(), "EX9-020".to_string()],
            "the attacked Lv.5 became EX9-020 for free"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 11000 DP attacker lost the battle to the now-12000 DP defender"
        );
    }

    // [On Play]: return 1 opponent level-5-or-lower Digimon to the deck bottom; a level-6 opponent is
    // NOT a legal target (revert-proof for max_level(5)).
    #[test]
    fn on_play_returns_low_level_opponent_only() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12; // above the play cost of 7
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-020".into()];
        g.players[1].battle.push(inst(2, &["T-OPP5"])); // Lv.5 — legal
        g.players[1].battle.push(inst(3, &["T-OPP6"])); // Lv.6 — NOT legal
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the Lv.5 opponent left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP5"),
            "returned to the BOTTOM of the deck"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Lv.6 opponent is not a legal target"
        );
    }

    // [When Digivolving]: same body, driven through a real digivolve.
    #[test]
    fn when_digivolving_returns_low_level_opponent_only() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6, &BLUE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // above the digivolve cost of 4
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BLUE5"]));
        g.players[0].hand = vec!["EX9-020".into()];
        g.players[0].deck = vec!["T-OPP5".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(2, &["T-OPP5"]));
        g.players[1].battle.push(inst(3, &["T-OPP6"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-020"));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 2));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 3));
    }

    // [All Turns] observer: a NON-battle leave of your OWN Lv.6 Digimon offers the DNA-into-hand box;
    // the leaving Lv.6 may itself be one of the 2 DNA materials (Q4763). Driven by a real, non-battle
    // `Op::ReturnToHand` (via the test-only BOUNCER Tamer) so the board-wide `When::WouldLeaveBoard` sweep
    // actually runs.
    #[test]
    fn any_lv6_would_leave_offers_dna() {
        let reg = Registry::new(vec![&CARD, &BOUNCER, &SRC_BLUE, &SRC_RED, &OMNI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5; // above the Bouncer's play cost of 1
        g.next_iid = 40;
        // CresGarurumon (the observer) + two Lv.6 materials on your side.
        g.players[0].battle.push(inst(1, &["EX9-020"]));
        g.players[0].battle.push(inst(2, &["T-SRCB"])); // the LEAVING Lv.6 (a DNA material)
        g.players[0].battle.push(inst(3, &["T-SRCR"])); // the other DNA material
        g.players[0].hand = vec!["T-BOUNCE".into(), "T-OMNI".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 }, // play the Bouncer
            &[
                Answer::Iids(vec![2]), // the Bouncer's own pick: bounce T-SRCB to hand
                // The one DNA window: options [T-OMNI, EX9-020, T-SRCB, T-SRCR] — the target + the
                // leaver + the other material (CresGarurumon itself, index 1, is skipped).
                Answer::Indices(vec![0, 2, 3]),
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "T-SRCB left the battle area (bounced, then consumed as a DNA material)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OMNI")),
            "the two Lv.6 materials DNA digivolved into Omnimon Alter-S, got {:?}",
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack_top().cloned())
                .collect::<Vec<_>>()
        );
    }

    // "any of your level 6" includes CresGarurumon ITSELF: its own non-battle leave (delivered via the
    // `WouldLeaveSelf` branch) offers the DNA box, with itself as a DNA material.
    #[test]
    fn own_lv6_leave_offers_dna() {
        let reg = Registry::new(vec![&CARD, &BOUNCER, &SRC_RED, &OMNI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // CresGarurumon (iid 1, a Lv.6) is BOTH the observer and the leaver here.
        g.players[0].battle.push(inst(1, &["EX9-020"]));
        g.players[0].battle.push(inst(2, &["T-SRCR"])); // the other Lv.6 material
        g.players[0].hand = vec!["T-BOUNCE".into(), "T-OMNI".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![1]), // the Bouncer's own pick: bounce CresGarurumon ITSELF
                // The one DNA window: options [T-OMNI, EX9-020, T-SRCR] — the target + itself + the
                // red Lv.6.
                Answer::Indices(vec![0, 1, 2]),
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "CresGarurumon left the battle area (bounced, then consumed as a DNA material)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OMNI")),
            "CresGarurumon's own leave still offered the DNA-into-hand box, got {:?}",
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack_top().cloned())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn declining_own_leave_is_not_asked_again() {
        let reg = Registry::new(vec![&CARD, &SLAYER, &SRC_RED, &OMNI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-020"])); // observer, leaver and DNA material
        g.players[0].battle.push(inst(2, &["T-SRCR"])); // the other Lv.6 material
        g.players[0].hand = vec!["T-SLAY".into(), "T-OMNI".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![1]), Answer::Bool(false)],
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|c| c == "T-OMNI"));
        assert!(c.players[0].trash.iter().any(|c| c == "EX9-020"));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
    }

    // A BATTLE leave ("other than in battle") does NOT offer the box — driven by a real battle death.
    #[test]
    fn battle_leave_is_not_covered() {
        let reg = Registry::new(vec![&CARD, &SRC_BLUE, &OMNI, &KILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // favours p1
        g.next_iid = 40;
        // CresGarurumon is ALSO suspended: EX9-020 prints ＜Blocker＞, and an unsuspended one here
        // would offer to redirect the attack onto itself instead — irrelevant to what this test is
        // isolating (the WouldLeave/battle distinction), so it is kept out of the way.
        g.players[0].battle.push({
            let mut c = inst(1, &["EX9-020"]);
            c.suspended = true;
            c
        });
        let mut leaver = inst(2, &["T-SRCB"]); // the Lv.6 that will die IN BATTLE
        leaver.suspended = true; // §11-2: only a suspended Digimon may be attacked
        g.players[0].battle.push(leaver);
        g.players[0].hand = vec!["T-OMNI".into()];
        g.players[1].battle.push(inst(10, &["T-KILL"])); // 13000 DP > T-SRCB's 11000
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[], // no DNA gate is ever asked
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "T-SRCB died in battle"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-OMNI".to_string()],
            "a battle leave is not covered by the [All Turns] observer — no DNA digivolve happened"
        );
    }

    // Inherited [Your Turn]: the carrier carries the §11-2-7-2/3 attack-target lock.
    #[test]
    fn inherited_your_turn_attack_target_lock() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-020", "T-HOST"]));
        g.turn = 0; // your turn → the restriction is live
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1; // opponent's turn → off
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "the [Your Turn] restriction is off on the opponent's turn"
        );
    }
}
