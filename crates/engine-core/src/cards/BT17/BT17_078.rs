//! BT17-078 Omnimon ACE（オメガモンACE） — Digimon / White / Lv.7 / DP 15000 / play 9 / Mega / Vaccine /
//!   [Holy Warrior]/[Royal Knight].
//! Digivolve (DNA): [DNA Digivolution] Lv.6 w/[Greymon] in name + Lv.6 w/[Garurumon] in name: Cost 0.
//! Effect: {Hand}[Counter] ＜Blast DNA Digivolve ([WarGreymon] + [MetalGarurumon])＞ (1 of your
//!           specified Digimon and 1 specified card in the hand may DNA digivolve into this card.)
//!         ＜Raid＞ ＜Blocker＞
//!         [On Play] [When Digivolving] If DNA digivolving, choose 1 of your opponent's Digimon, and
//!           return it and all of their Digimon with the same level as it to the bottom of the deck.
//!           Then, delete 1 of their Digimon.
//! Special Rule: ＜Overflow (-5)＞
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2851, Q6006, §2-3-1-2, §2-3-1-3, §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_078::BLAST_SET_PROMPT;
use crate::decision::prompt::catalog::bt17_078::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_078::RETURN_PICK;

fn is_blast_source(ctx: &Ctx, source: DnaSource) -> bool {
    ctx.blast_dna_material_available(source, &CARD)
}

fn hand_counter_blast_dna(ctx: &Ctx) -> RunResult {
    // Either designated name may occupy the field slot; the shared DNA matcher checks the pair.
    let field_cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| is_blast_source(ctx, DnaSource::Field(iid.clone())))
        .collect();
    let hand_cands: Vec<CardId> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, _)| is_blast_source(ctx, DnaSource::Hand(*index)))
        .map(|(_, card)| card.clone())
        .collect();
    if field_cands.is_empty() || hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast DNA Digivolve＞ is optional (a Counter the player may decline): ONE window with
    // an all-or-none combo set — confirming with only the (preselected) ACE target = decline.
    let Some(ace_pos) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    let hand_slot: Vec<DnaSourceCand> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, _)| is_blast_source(ctx, DnaSource::Hand(*index)))
        .map(|(i, c)| DnaSourceCand::Zone {
            zone: CardZone::Hand,
            index: i,
            card: c.clone(),
        })
        .collect();
    let Some(choice) = ctx.pick_dna_set_prompt(
        DnaTargetSlot {
            zone: CardZone::Hand,
            candidates: vec![(ace_pos, CARD.number.to_string())],
        },
        DnaSourceSlots::SlotsMin0 {
            slots: [
                field_cands.into_iter().map(DnaSourceCand::Field).collect(),
                hand_slot,
            ],
            headings: [
                crate::cards::common::GROUP_BLAST_DNA_FIELD.clone(),
                crate::cards::common::GROUP_BLAST_DNA_HAND.clone(),
            ],
        },
        Some(&|_, field, hand| ctx.blast_dna_set_available(ace_pos, field, hand)),
        &BLAST_SET_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing); // declined (target only) — or nothing offerable
    };
    let [
        DnaPickedSource::Field(field_source),
        DnaPickedSource::Zone {
            zone: CardZone::Hand,
            index,
        },
    ] = choice.sources
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDnaDigivolve {
        hand_index: choice.target_idx,
        field_source,
        hand_source: index,
    }]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "If DNA digivolving" — the §8-2 flag on the digivolve event (a Blast DNA or a standard DNA
    // digivolve sets `dna: true`; an [On Play] play or a non-DNA digivolve does not).
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        // "choose 1 of your opponent's Digimon, and return it and all of their Digimon with the same
        // level as it to the bottom of the deck."
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RETURN_PICK)?
        {
            let level = top_card_def(ctx.game, ctx.registry, &target)
                .map_or(CardNumber::ABSENT, |d| d.effective_level());
            if level.exists() {
                // Return every opponent Digimon at that level (incl. the chosen one).
                for iid in
                    ctx.all_digimons(Filter::opponent_digimon().min_level(level).max_level(level))
                {
                    ops.push(Op::ReturnToDeckBottom { iid, top: false });
                }
            } else {
                // a level-less chosen Digimon: only it returns (no "same level" set to add).
                ops.push(Op::ReturnToDeckBottom {
                    iid: target,
                    top: false,
                });
            }
        }
    }
    if ops.is_empty() {
        delete_after_return(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            delete_after_return(ctx)
        }))
    }
}

// Q2851: this step is independent of the DNA condition and actual return count.
fn delete_after_return(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-078",
    name: "オメガモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(9),
    // The printed standard digivolve line: Red/Blue Lv.6 cost 5.
    // Printed "Red/Blue Lv.6" = OR (§4-24) → two single-colour lines (a one-line
    // `&[Red, Blue]` ANDs them, wrongly demanding a source that is BOTH colours).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolution] Lv.6 w/[Greymon] in name + Lv.6 w/[Garurumon] in name: Cost 0 — the
    // names ride the index-aligned `dna_card_reqs` pair (§2-3-1-3 contains,).
    blast_dna: Some(["ウォーグレイモン", "メタルガルルモン"]),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: None,
            level: Some(6),
        },
        cost: 0,
    }],
    dna_card_reqs: &[[
        Some(DnaCardReq::Contains("グレイモン")),
        Some(DnaCardReq::Contains("ガルルモン")),
    ]],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    also_named: &["オメガモン"],
    properties: &[Property::Raid, Property::Blocker, Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast DNA Digivolve ([WarGreymon] + [MetalGarurumon])＞ (1 of your specified Digimon and 1 specified card in the hand may DNA digivolve into this card.)",
                "[手札]【カウンター】≪ブラストジョグレス《「ウォーグレイモン」+「メタルガルルモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）",
                "［手牌］【反擊】《BLAST合體進化《「戰鬥暴龍獸」+「鋼鐵加魯魯獸」》》（以我方1隻指定的數碼寶貝和手牌中1張指定的卡片，可以合體進化成這張卡片）",
                "[手牌]【反击】《突风合步<“战斗暴龙兽”+“钢铁加鲁鲁兽”>》（可以将我方1只指定的数码宝贝和手牌中1张指定的卡牌，合步进化成此卡牌）",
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
                "[On Play] [When Digivolving] If DNA digivolving, choose 1 of your opponent's Digimon, and return it and all of their Digimon with the same level as it to the bottom of the deck. Then, delete 1 of their Digimon.",
                "【登場時】【進化時】ジョグレス進化していたなら、相手のデジモン1体を選び、選んだデジモンと同じLv.の相手のデジモン全てをデッキの下に戻す。その後、相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】若進行合體進化，選擇對方1隻數碼寶貝，將對方全數Lv.和選擇的數碼寶貝相同的數碼寶貝放回卡組下面。之後，消滅對方1隻數碼寶貝。",
                "【登场时】【进化时】若进行了合步进化，则选择对方的1只数码宝贝，将对方所有与被选中的数码宝贝Lv.数值相同的数码宝贝放回到其卡组最下方。此后，消灭对方的1只数码宝贝。",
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
                run: |ctx| hand_counter_blast_dna(ctx),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_colour_digivolve_is_or_not_and() {
        // Printed "X/Y" digivolve = OR (§4-24): every printed colour line is single-colour so a
        // mono-colour source qualifies. A one-line `&[X, Y]` ANDs them (reverting this split fails).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    static WARGREYMON: CardDef = CardDef {
        number: "T-WG",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static METALGARURUMON: CardDef = CardDef {
        number: "T-MG",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE_L5_A: CardDef = CardDef {
        number: "T-F5A",
        name: "Foe5amon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_L5_B: CardDef = CardDef {
        number: "T-F5B",
        name: "Foe5bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_L6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_alias_and_dna_req() {
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::Overflow(5)));
        assert!(crate::test_name_is(&CARD, "オメガモン"));
        assert!(crate::test_name_is(&CARD, "オメガモンACE"));
        assert_eq!(CARD.dna.len(), 1);
        assert_eq!(
            CARD.dna_card_reqs,
            &[[
                Some(DnaCardReq::Contains("グレイモン")),
                Some(DnaCardReq::Contains("ガルルモン")),
            ]]
        );
    }

    // Regression: the STANDARD DNA path requires the "w/[Greymon] in name" +
    // "w/[Garurumon] in name" sides — two wrong-named Lv.6s (the old bare Lv.6+Lv.6 shape) are
    // rejected, and the named pair fuses in EITHER §8-2-2 order. Revert `dna_card_reqs` to `&[]` →
    // the wrong-named pair fuses → this fails.
    #[test]
    fn standard_dna_requires_greymon_and_garurumon_names() {
        let reg = Registry::new(vec![&CARD, &WARGREYMON, &METALGARURUMON, &FOE_L6]);
        // Negative: two wrong-named Lv.6s.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-F6"]));
        g.players[0].battle.push(inst(2, &["T-F6"]));
        g.players[0].hand = vec!["BT17-078".into()];
        g.players[0].deck = vec!["T-F6".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT17-078".to_string()),
            "a wrong-named Lv.6+Lv.6 pair no longer satisfies the named line (r={r:?})"
        );
        // Positive + §8-2-2 either-order: MetalGarurumon listed FIRST, WarGreymon second.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 4;
        g2.memory = 5;
        g2.next_iid = 30;
        g2.players[0].battle.push(inst(1, &["T-MG"]));
        g2.players[0].battle.push(inst(2, &["T-WG"]));
        g2.players[0].hand = vec!["BT17-078".into()];
        g2.players[0].deck = vec!["T-F6".into(); 3];
        let mut e2 = Engine::new(g2, &reg);
        let mut r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r2 == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r2 = match e2.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e2.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e2.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e2.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-078")),
            "[MetalGarurumon]+[WarGreymon] fuses in the swapped §8-2-2 order"
        );
    }

    // §2-3-1-2: [WarGreymon] is an exact name; BlackWarGreymon cannot open this Counter.
    #[test]
    fn blast_name_line_rejects_blackwargreymon() {
        static BLK_WARGREY: CardDef = CardDef {
            number: "T-BWG",
            name: "ブラックウォーグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLK_WARGREY, &METALGARURUMON, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BWG"])); // Meets the ordinary red Lv.6 DNA side, but NOT the specified exact name
        g.players[0].hand = vec!["BT17-078".into(), "T-MG".into()];
        g.players[1].battle.push(inst(13, &["T-F6"])); // the attacker
        g.players[1].security = vec!["T-F6".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 13,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no Counter is offered; the attack resolves"
        );
        assert!(e.decision().is_none());
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-BWG".to_string()]
        );
        assert_eq!(e.committed().players[0].hand.len(), 2);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT17-078".to_string()),
            "no Blast window fired — BlackWarGreymon is not an exact [WarGreymon]"
        );
    }

    // {Hand}[Counter] ＜Blast DNA Digivolve＞: fuse a field [WarGreymon] + a hand [MetalGarurumon] into
    // Omnimon ACE; then (DNA path) bounce same-level opponents + delete. REVERT-PROOF on the DNA path.
    #[test]
    fn blast_dna_fuses_and_bounces_same_level_then_deletes() {
        let reg = Registry::new(vec![
            &CARD,
            &WARGREYMON,
            &METALGARURUMON,
            &FOE_L5_A,
            &FOE_L5_B,
            &FOE_L6,
        ]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        // p0: a field WarGreymon (Lv6) + the ACE & a MetalGarurumon in hand.
        g.players[0].battle.push(inst(1, &["T-WG"]));
        g.players[0].hand = vec!["BT17-078".into(), "T-MG".into()];
        // p1: two Lv5 + one Lv6; attacks the player (opens the counter window).
        g.players[1].battle.push(inst(10, &["T-F5A"]));
        g.players[1].battle.push(inst(11, &["T-F5B"]));
        g.players[1].battle.push(inst(12, &["T-F6"]));
        g.players[1].battle.push(inst(13, &["T-F6"])); // the attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 13,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The one Blast window: the ACE target + the field WarGreymon + the hand
                // MetalGarurumon (all-or-none combos).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "BT17-078",
                    &["T-WG", "T-MG"],
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let prompt = e.decision().unwrap().prompt.label.as_ref();
                    if prompt == Some(&RETURN_PICK) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else if prompt == Some(&DELETE_PICK) {
                        assert!(
                            !options.contains(&10) && !options.contains(&11),
                            "returned instances must already be gone at the delete question"
                        );
                        assert!(
                            !e.game().players[1]
                                .battle
                                .iter()
                                .any(|i| i.iid == 10 || i.iid == 11)
                        );
                        assert!(options.contains(&12));
                        e.answer_choice(Answer::Iids(vec![12]))
                    } else {
                        e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                    }
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The ACE fused (a battle instance whose top is Omnimon ACE).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-078")),
            "blast-DNA fused into Omnimon ACE"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT17-078"),
            "ACE left hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-MG"),
            "hand MetalGarurumon left hand"
        );
        assert_eq!(r, StepResult::Idle);
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the independent delete also resolved"
        );
        assert!(c.players[1].trash.iter().any(|card| card == "T-F6"));
        // Both Lv5 opponents bounced to the deck bottom (same-level return).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv5 (chosen) returned"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the other Lv5 returned (same level)"
        );
    }

    // [On Play] WITHOUT DNA (a plain play): no bounce, but the "then delete 1" still runs (Q2851).
    #[test]
    fn on_play_non_dna_still_deletes() {
        let reg = Registry::new(vec![&CARD, &FOE_L5_A, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-078".into()];
        g.players[1].battle.push(inst(10, &["T-F5A"]));
        g.players[1].battle.push(inst(11, &["T-F6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_delete = false;
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    // On a non-DNA play the ONLY Digimon pick is the unconditional "delete 1"
                    // (the DNA-gated return clause is skipped) — so exactly one such pick appears.
                    digimon_picks += 1;
                    saw_delete = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(saw_delete, "the unconditional delete pick was offered");
        assert_eq!(
            digimon_picks, 1,
            "only the delete pick (no DNA return pick) on a non-DNA play"
        );
        // Only ONE opponent deleted (no same-level bounce on a non-DNA play).
        let remaining = c.players[1].battle.len();
        assert_eq!(remaining, 1, "exactly 1 opponent deleted (no DNA bounce)");
    }
}
