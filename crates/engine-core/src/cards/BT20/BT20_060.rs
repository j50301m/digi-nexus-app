//! BT20-060 Alphamon: Ouryuken ACE（アルファモン：王竜剣ACE） — Digimon / Black·Yellow·Red / Lv.7 / DP 16000 / play 9 / Mega /
//!   Vaccine / [NO DATA]·[X Antibody]·[Royal Knight]·[Chronicle].
//! Digivolve: Black/Yellow/Red Lv.6: Cost 6 (standard, single-colour OR lines §4-24).
//! Digivolve (DNA): [DNA Digivolve] Black Lv.6 + yellow/red Lv.6: Cost 0.
//! [Effect]
//!   {Hand} [Counter] ＜Blast DNA Digivolve ([Alphamon] + [Ouryumon])＞
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -15000 DP until the end of their
//!     turn. Then, if DNA digivolving, trash your opponent's top security card and ＜Recovery +1 ≪Deck≫＞.
//!   [All Turns] [Once per Turn] When security stacks are removed from, gain 3 memory.
//!   [Special Rule] ＜Overflow (-5)＞
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4398 — a Digimon whose DP hits 0 from the -15000 is NOT deleted mid-effect; all 0-DP Digimon are
//!   deleted together once the whole [On Play]/[When Digivolving] resolves. Q4399
//!   — [Security] effects take precedence over "when a card is removed from security" on a simultaneous check.
//!
//! - DNA req "Black Lv.6 + yellow/red Lv.6: Cost 0" = a colour-OR right side → TWO `DnaReq` entries
//!   (Black Lv.6 + Yellow Lv.6) and (Black Lv.6 + Red Lv.6), the in-set BT20-037 idiom (the matcher tries
//!   both left/right orderings, so Black on either side is fine).
//!
//! References: §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_060::BLAST_SET_PROMPT;
use crate::decision::prompt::catalog::bt20_060::DEBUFF_PICK;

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
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your opponent's Digimon gets -15000 DP until the end of their turn." (mandatory if a target).
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -15000,
            duration: until_their_turn_end(ctx),
        });
    }
    // "Then, if DNA digivolving, trash your opponent's top security card and ＜Recovery +1 (Deck)＞."
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        ops.push(Op::TrashSecurityTop { player: opp, n: 1 });
        ops.push(Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[All Turns][Once per Turn]` `When::WhenSecurityRemoved`: gain 3 memory.
fn on_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 3,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-060",
    name: "アルファモン：王竜剣ACE",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(9),
    // Standard digivolve "Black/Yellow/Red Lv.6: Cost 6" — a multi-colour ACE = single-colour OR lines
    // (§4-24; sibling BT20-045 Examon ACE idiom). Coexists with the DNA digivolve line below.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    // DNA "Black Lv.6 + yellow/red Lv.6: Cost 0" = colour-OR right side → two DnaReq entries (BT20-037 idiom).
    blast_dna: Some(["アルファモン", "オウリュウモン"]),
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            cost: 0,
        },
    ],
    traits: &[
        crate::TypeTrait::NO_DATA,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CHRONICLE,
    ],
    also_named: &["アルファモン：王竜剣"],
    properties: &[Property::Overflow(5)],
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
                "{Hand} [Counter] ＜Blast DNA Digivolve ([Alphamon] + [Ouryumon])＞",
                "[手札]【カウンター】≪ブラストジョグレス《「アルファモン」+「オウリュウモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）",
                "［手牌］【反擊】《BLAST合體進化《「阿爾法獸」+「王龍獸」》》（以我方1隻指定的數碼寶貝和手牌中1張指定的卡片，可以合體進化成這張卡片）",
                "[手牌]【反击】《突风合步<“阿尔法兽”+“王龙兽”>》（可以将我方1只指定的数码宝贝和手牌中1张指定的卡牌，合步进化成此卡牌）",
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -15000 DP until the end of their turn. Then, if DNA digivolving, trash your opponent's top security card and ＜Recovery +1(Deck)＞.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-15000。その後、ジョグレス進化していたなら、相手のセキュリティを上から1枚破棄し、≪リカバリー+1《デッキ》≫。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-15000。之後，若進行合體進化，從對方安全區最上面廢除1張卡片、《復活+1《卡組》》。",
                "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-15000。此后，若进行了合步进化，则丢弃对方安防区最上方的1张卡牌，且《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once per Turn] When security stacks are removed from, gain 3 memory.",
                "【お互いのターン】[ターンに1回]セキュリティが減ったとき、メモリー+3。",
                "【雙方回合】［每回合1次］安全區卡片減少時，記憶體+3。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，内存值+3。",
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
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Black Lv.6 [Alphamon] DNA source / Blast field source.
    static ALPHAMON: CardDef = CardDef {
        number: "T-ALPHA",
        name: "アルファモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A Red Lv.6 [Ouryumon] DNA source / Blast hand source.
    static OURYUMON: CardDef = CardDef {
        number: "T-OURYU",
        name: "オウリュウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A p0 Digimon whose [Main] trashes the TOP of p0's OWN security (drives WhenSecurityRemoved).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-STR",
        name: "SecTrasher",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    #[test]
    fn ace_alias_overflow_and_dna() {
        assert!(
            CARD.properties.contains(&Property::Overflow(5)),
            "＜Overflow (-5)＞"
        );
        assert!(
            crate::test_name_is(&CARD, "アルファモン：王竜剣"),
            "ACE alias"
        );
        assert!(crate::test_name_is(&CARD, "アルファモン：王竜剣ACE"));
        assert_eq!(
            CARD.dna.len(),
            2,
            "two DnaReq entries (Black+Yellow / Black+Red)"
        );
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "standard digivolve = Black/Yellow/Red Lv.6 single-colour OR lines"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() == 1),
            "single-colour OR lines (§4-24)"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody HYPHEN canonical"
        );
    }

    // box0 {Hand}[Counter] ＜Blast DNA Digivolve＞: while the opponent attacks the player, the ACE
    // fuses a field [Alphamon] + a hand [Ouryumon] into itself for free during the counter window.
    #[test]
    fn hand_counter_blast_dna_digivolves_for_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ALPHAMON, &OURYUMON, &ATTACKER, &JUNK]);
        let mut g = base();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-ALPHA"])); // the field [Alphamon] source
        g.players[0].hand = vec!["BT20-060".into(), "T-OURYU".into()]; // the ACE + a hand [Ouryumon]
        g.players[0].security = vec!["T-JUNK".into()]; // 1 check → 1 counter window
        g.players[1].battle.push(inst(20, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "BT20-060",
                    &["T-ALPHA", "T-OURYU"],
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-060")),
            "blast-DNA-digivolved into Alphamon: Ouryuken ACE, fusing the field + hand sources"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the field source (iid 1) was consumed as DNA material"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OURYU"),
            "the hand [Ouryumon] source left the hand"
        );
        assert_eq!(c.memory, -3, "＜Blast DNA Digivolve＞ pays no cost");
    }

    // DNA digivolve (Black [Alphamon] + Red [Ouryumon]): -15000 DP, then trash opp top sec + ＜Recovery +1＞.
    #[test]
    fn dna_digivolve_debuffs_trashes_sec_and_recovers() {
        let reg = Registry::new(vec![&CARD, &ALPHAMON, &OURYUMON, &OPP, &JUNK]);
        let mut g = base();
        // Two DNA sources on the field: Black Lv.6 [Alphamon] + Red Lv.6 [Ouryumon].
        g.players[0].battle.push(inst(1, &["T-ALPHA"]));
        g.players[0].battle.push(inst(2, &["T-OURYU"]));
        g.players[0].hand = vec!["BT20-060".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()]; // §8-1-3 draw + ＜Recovery＞ fuel
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 12000 → -15000 = below 0
        g.players[1].security = vec![
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
        ];
        let my_sec_before = g.players[0].security.len();
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The ACE fused (a battle instance whose top is Alphamon: Ouryuken ACE).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-060")),
            "DNA digivolved into Alphamon: Ouryuken ACE"
        );
        // -15000 brought the opponent to 0 DP → deleted at end-of-effect (Q4398).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent (12000 − 15000 ≤ 0) was deleted"
        );
        // DNA path: opp top sec trashed + ＜Recovery +1＞ added to own security.
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before - 1,
            "opponent top security was trashed (DNA path)"
        );
        assert_eq!(
            c.players[0].security.len(),
            my_sec_before + 1,
            "＜Recovery +1＞ added a security card (DNA path)"
        );
    }

    // [On Play] WITHOUT DNA (a plain play): -15000 still applies, but NO sec-trash / Recovery (the DNA gate).
    #[test]
    fn non_dna_play_only_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &JUNK]);
        let mut g = base();
        g.memory = 9;
        g.players[0].hand = vec!["BT20-060".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec![SecCard::down("T-JUNK".into())];
        let my_sec_before = g.players[0].security.len();
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent deleted by -15000"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before,
            "no opp sec trash on a non-DNA play"
        );
        assert_eq!(
            c.players[0].security.len(),
            my_sec_before,
            "no ＜Recovery＞ on a non-DNA play"
        );
    }

    // [All Turns][OPT]: a security removal → gain 3 memory.
    #[test]
    fn security_removed_gains_three_memory() {
        let reg = Registry::new(vec![&CARD, &SEC_TRASHER, &JUNK]);
        let mut g = base();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT20-060"])); // the reactor
        g.players[0].battle.push(inst(2, &["T-STR"])); // trashes p0's own top security
        g.players[0].security = vec![SecCard::down("T-JUNK".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(c.memory, 3, "gained 3 memory from the security removal");
    }
}
