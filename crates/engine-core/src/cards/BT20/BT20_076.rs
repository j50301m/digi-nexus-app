//! BT20-076 Imperialdramon: Dragon Mode ACE（インペリアルドラモン：ドラゴンモードACE） — digimon / purple·red / Lv.6 / DP 12000 / play 7 / Mega / Virus / [Ancient Dragon].
//! Digivolve: colors purple·red; cost 4; level 5.
//! Effect: [特殊進化] 〔ジョグレス〕紫Lv.5+赤Lv.5:コスト0 指定のデジモン2体を重ね、アクティブで進化する
//! [手札]【カウンター】≪ブラストジョグレス《「ディノビーモン」+「パイルドラモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）【登場時】【進化時】DP11000以下の相手のデジモン1体を消滅させる。その後、ジョグレス進化していたなら、このデジモンを手札/トラッシュの「インペリアルドラモン：ファイターモード」にコストを支払わずに進化できる。
//! [特別ルール] ≪オーバーフロー《-4》≫（エリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt20_076 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_076::BLAST_SET_PROMPT;
use crate::decision::prompt::catalog::bt20_076::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_076::FM_PICK;

/// Blast DNA uses either named material on the field and its partner in hand.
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

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent ≤11000 DP Digimon; then, if DNA digivolving,
/// optionally digivolve THIS into [Imperialdramon: Fighter Mode] from hand or trash for free.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 of your opponent's Digimon with 11000 DP or less." (mandatory if a target exists).
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(11000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: target });
    }
    if ops.is_empty() {
        digivolve_fighter_mode(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            digivolve_fighter_mode(ctx, me)
        }))
    }
}

fn digivolve_fighter_mode(ctx: &Ctx, me: Iid) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        // Combined hand + trash [Imperialdramon: Fighter Mode] candidates — the engine's own
        // enumeration (Q1740: free is not a waiver of the requirements — either origin).
        let fighter_mode_slots = |zone| {
            ctx.effect_digivolve_candidates(
                &me,
                zone,
                &crate::effect_evolution::catalog::bt20_076::RESPECT.mode(),
                LineScope::PrintedRequirements,
                None,
                &|d| d.is_digimon_card() && d.matches_name(&query::NAME_EXACT_3),
            )
        };
        let hand_cands: Vec<usize> = fighter_mode_slots(CardZone::Hand);
        let trash_cands: Vec<usize> = fighter_mode_slots(CardZone::Trash);
        if !hand_cands.is_empty() || !trash_cands.is_empty() {
            // Present hand candidates first, then trash candidates, as one labeled pick list.
            let mut opts: Vec<CardId> = Vec::new();
            let mut zones: Vec<CardZone> = Vec::new();
            for &i in &hand_cands {
                if let Some(c) = ctx.game.own_hand().get(i).cloned() {
                    opts.push(c);
                    zones.push(CardZone::Hand);
                }
            }
            for &i in &trash_cands {
                if let Some(c) = ctx.game.trash(p).get(i).cloned() {
                    opts.push(c);
                    zones.push(CardZone::Trash);
                }
            }
            if let Some(&pos) = ctx
                .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &FM_PICK)?
                .first()
            {
                if pos < hand_cands.len() {
                    if let Some(&hand_index) = hand_cands.get(pos) {
                        ops.push(Op::EffectDigivolveFromHand {
                            controller: ctx.controller,
                            target: me,
                            hand_index,
                            payment: Payment::WithoutPaying,
                            requirements: crate::effect_evolution::catalog::bt20_076::RESPECT
                                .mode(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        });
                    }
                } else if let Some(&trash_index) = trash_cands.get(pos - hand_cands.len()) {
                    ops.push(Op::EffectDigivolveFromTrash {
                        controller: ctx.controller,
                        target: me,
                        trash_index,
                        payment: Payment::WithoutPaying,
                        requirements: crate::effect_evolution::catalog::bt20_076::RESPECT.mode(),
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    });
                }
            }
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT20-076",
    name: "インペリアルドラモン：ドラゴンモードACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Purple, Red]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    blast_dna: Some(["ディノビーモン", "パイルドラモン"]),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(5),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::ANCIENT_DRAGON],
    also_named: &["インペリアルドラモン：ドラゴンモード"],
    properties: &[Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast DNA Digivolve ([Dinobeemon] + [Paildramon])＞ (1 of your specified Digimon and 1 specified card in the hand may DNA digivolve into this card.)",
                "[手札]【カウンター】≪ブラストジョグレス《「ディノビーモン」+「パイルドラモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）",
                "［手牌］【反擊】《BLAST合體進化《「恐蜂獸」+「機甲龍獸」》》（以我方1隻指定的數碼寶貝和手牌中1張指定的卡片，可以合體進化成這張卡片）",
                "[手牌]【反击】《突风合步<“恐蜂兽”+“机甲龙兽”>》（可以将我方1只指定的数码宝贝和手牌中1张指定的卡牌，合步进化成此卡牌）",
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 11000 DP or less. Then, if DNA digivolving, this Digimon may digivolve into [Imperialdramon: Fighter Mode] in the hand or trash without paying the cost.",
                "【登場時】【進化時】DP11000以下の相手のデジモン1体を消滅させる。その後、ジョグレス進化していたなら、このデジモンを手札/トラッシュの「インペリアルドラモン：ファイターモード」にコストを支払わずに進化できる。",
                "【登場時】【進化時】消滅對方1隻DP值11000以下的數碼寶貝。之後，若進行合體進化，此數碼寶貝不需耗費消耗值即可進化成手牌/廢卡區中的「帝皇龍甲獸：戰鬥型態」。",
                "【登场时】【进化时】消灭对方1只DP不高于11000的数码宝贝。此后，若进行了合步进化，则可以不支付费用将此数码宝贝进化成手牌/废弃区中的“帝皇龙甲兽：战士形态”。",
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

    static DINOBEEMON: CardDef = CardDef {
        number: "T-DINO",
        name: "ディノビーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static PAILDRAMON: CardDef = CardDef {
        number: "T-PAIL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static IDM_FM: CardDef = CardDef {
        number: "T-FM",
        name: "インペリアルドラモン：ファイターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The same name, but its only line wants a GREEN Lv.6 — the purple·red ACE never meets it.
    static IDM_FM_GREEN: CardDef = CardDef {
        number: "T-FMG",
        name: "インペリアルドラモン：ファイターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn dual_lines_alias_overflow_and_dna() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        assert!(
            crate::test_name_is(&CARD, "インペリアルドラモン：ドラゴンモード"),
            "ACE alias to the base name"
        );
        assert!(crate::test_name_is(
            &CARD,
            "インペリアルドラモン：ドラゴンモードACE"
        ));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert_eq!(CARD.dna.len(), 1);
        assert_eq!(CARD.dna[0].cost, 0);
    }

    // box #0 {Hand}[Counter] ＜Blast DNA Digivolve＞: fuse a field [Dinobeemon] + a hand [Paildramon]
    // into this card for free during an opponent's attack (a counter window).
    #[test]
    fn counter_blast_dna_fuses_field_dinobeemon_and_hand_paildramon() {
        let reg = Registry::new(vec![&CARD, &DINOBEEMON, &PAILDRAMON, &OPP]);
        let mut g = base();
        g.turn = 1; // opponent's turn — a counter window
        g.turn_count = 9;
        g.memory = -10; // memory on p1's (the attacker's) side — the turn hasn't ended
        g.players[0].battle.push(inst(1, &["T-DINO"])); // field [Dinobeemon]
        g.players[0].hand = vec!["BT20-076".into(), "T-PAIL".into()];
        g.players[0].deck = vec!["T-DINO".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // the attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "BT20-076",
                    &["T-DINO", "T-PAIL"],
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-076")),
            "blast-DNA fused into Imperialdramon: Dragon Mode ACE"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PAIL"),
            "hand Paildramon left hand"
        );
    }

    #[test]
    fn counter_blast_dna_accepts_reverse_field_paildramon_and_hand_dinobeemon() {
        let reg = Registry::new(vec![&CARD, &DINOBEEMON, &PAILDRAMON, &OPP]);
        let mut g = base();
        g.turn = 1; // opponent's turn — a counter window
        g.turn_count = 9;
        g.memory = -10; // memory on p1's (the attacker's) side — the turn hasn't ended
        g.players[0].battle.push(inst(1, &["T-PAIL"])); // reverse field [Paildramon]
        g.players[0].hand = vec!["BT20-076".into(), "T-DINO".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3]; // distinguish the bonus draw from the consumed material
        g.players[1].battle.push(inst(10, &["T-OPP"])); // the attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 60 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "BT20-076",
                    &["T-PAIL", "T-DINO"],
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the reverse Blast DNA and its effects resolved"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-076")),
            "blast-DNA fused into Imperialdramon: Dragon Mode ACE"
        );
        let fused = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT20-076"))
            .unwrap();
        assert!(
            fused.stack().contains(&"T-DINO".to_string()),
            "the hand material is in the DNA stack"
        );
        assert!(
            fused.stack().contains(&"T-PAIL".to_string()),
            "the reverse field material is in the DNA stack"
        );
        assert_eq!(c.players[0].deck.len(), 2, "one DNA bonus draw");
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-DINO"),
            "hand Dinobeemon left hand"
        );
    }

    // box #1 [On Play]: a plain (non-DNA) play — delete 1 opponent ≤11000 DP Digimon; the FM digivolve
    // clause stays DNA-gated so it never even asks.
    #[test]
    fn on_play_plain_deletes_le_11000_no_fm_gate() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-076".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // an ≤11000 opp Digimon
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤11000 opponent was deleted on a plain play"
        );
    }

    // DNA digivolve (Purple Lv.5 + Red Lv.5) → [On Play]/[When Digivolving]: delete ≤11000, then (DNA)
    // digivolve into [Imperialdramon: Fighter Mode] from hand for free.
    #[test]
    fn dna_digivolve_deletes_then_digivolves_into_fm_free() {
        let reg = Registry::new(vec![&CARD, &DINOBEEMON, &PAILDRAMON, &IDM_FM, &OPP]);
        let mut g = base();
        // Two DNA sources in play (a Purple Lv.5 + a Red Lv.5).
        g.players[0].battle.push(inst(1, &["T-DINO"])); // purple Lv.5
        g.players[0].battle.push(inst(2, &["T-PAIL"])); // red Lv.5
        g.players[0].hand = vec!["BT20-076".into(), "T-FM".into()];
        g.players[0].deck = vec!["T-DINO".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // an ≤11000 opp Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // delete the opp
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    assert_eq!(e.game().players[1].trash, vec!["T-OPP"]);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the hand FM
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤11000 opponent was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FM")),
            "DNA digivolved → digivolved into [Imperialdramon: Fighter Mode] from hand free"
        );
    }
    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements" — the HAND
    // origin. The only [Fighter Mode] wants a GREEN Lv.6, so the ACE stays where it is.
    #[test]
    fn a_hand_target_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![
            &CARD,
            &DINOBEEMON,
            &PAILDRAMON,
            &IDM_FM,
            &IDM_FM_GREEN,
            &OPP,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DINO"]));
        g.players[0].battle.push(inst(2, &["T-PAIL"]));
        // T-FMG wants a GREEN Lv.6; T-FM wants a PURPLE Lv.6, which the ACE IS.
        g.players[0].hand = vec!["BT20-076".into(), "T-FMG".into(), "T-FM".into()];
        g.players[0].deck = vec!["T-DINO".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.iter().map(String::as_str).collect::<Vec<_>>(),
                        ["T-FM"],
                        "the green-line [Fighter Mode] is not a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FM")),
            "the ACE reached the usable [Fighter Mode]"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FMG"),
            "the refused [Fighter Mode] stayed in the hand"
        );
    }

    // The same, from the TRASH origin.
    #[test]
    fn a_trash_target_the_printed_line_rejects_is_not_offered() {
        let reg = Registry::new(vec![
            &CARD,
            &DINOBEEMON,
            &PAILDRAMON,
            &IDM_FM,
            &IDM_FM_GREEN,
            &OPP,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DINO"]));
        g.players[0].battle.push(inst(2, &["T-PAIL"]));
        g.players[0].hand = vec!["BT20-076".into()];
        // T-FMG wants a GREEN Lv.6; T-FM wants a PURPLE Lv.6, which the ACE IS.
        g.players[0].trash = vec!["T-FMG".into(), "T-FM".into()];
        g.players[0].deck = vec!["T-DINO".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.iter().map(String::as_str).collect::<Vec<_>>(),
                        ["T-FM"],
                        "the green-line [Fighter Mode] is not a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FM")),
            "the ACE reached the usable [Fighter Mode]"
        );
        assert_eq!(c.players[0].trash, ["T-FMG"], "the refused one stays");
    }
}
