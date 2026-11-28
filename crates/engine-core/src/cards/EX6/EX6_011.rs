//! EX6-011 RagnaLoardmon ACE（ラグナロードモンACE） — Digimon / Red·Black / Lv.7 / DP 15000 / play 9 / Mega / Virus /
//!   [Unique]·[Legend-Arms].
//! Digivolve (standard): Red/Black Lv.6: Cost 5 (§4-24 "Red/Black" = red OR black → two
//!   single-colour OR lines, the BT20-060 ACE idiom).
//! Digivolve (DNA): [DNA Digivolution] Red Lv.6 + black Lv.6: Cost 0 (a fixed colour PAIR — one red
//!   Lv.6 + one black Lv.6; the matcher tries both left/right orderings).
//! [Effect]
//!   {Hand} [Counter] ＜Blast DNA Digivolve ([Durandamon] + [BryweLudramon])＞ (1 of your specified
//!     Digimon and 1 specified card in the hand may DNA digivolve into this card.)
//!   ＜Raid＞ ＜Reboot＞
//!   [On Play] [When Digivolving] Trash the top card of your opponent's security stack, and this
//!     Digimon isn't affected by your opponent's effects until the end of their turn. Then, if DNA
//!     digivolving, ＜De-Digivolve 1＞ all of your opponent's Digimon and delete 1 of their Digimon.
//!   [Special Rule] ＜Overflow (-5)＞
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3707 — the "isn't affected by your opponent's effects" clause applies even when the opponent
//!   has 0 security cards (the trash-top-security step is skipped when empty, but the immunity still
//!   lands — the two are independent parts of the same box).
//!
//! - properties: ＜Raid＞ ＜Reboot＞ ＜Overflow (-5)＞ (§4-19 ACE).
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_011::BLAST_SET_PROMPT;
use crate::decision::prompt::catalog::ex6_011::DELETE_PICK;

/// The two named ＜Blast DNA Digivolve＞ materials. Durandamon (red Lv.6) + BryweLudramon (black Lv.6);
/// either name may sit on the field or in hand (the executor re-validates the DnaReq in both orders).
fn is_blast_material(ctx: &Ctx, source: DnaSource) -> bool {
    ctx.blast_dna_material_available(source, &CARD)
}

fn hand_counter_blast_dna(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Field sources: a controller battle-area [Durandamon]/[BryweLudramon] not restricted from
    // digivolving (the op re-validates the DnaReq colour+level).
    let field_cands: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|inst| {
            is_blast_material(ctx, DnaSource::Field(inst.iid()))
                && !ctx
                    .game
                    .restricted(ctx.registry, &inst.iid(), Restriction::Digivolve)
        })
        .map(|inst| inst.iid())
        .collect();
    // Hand sources: a [Durandamon]/[BryweLudramon] card in the controller's hand.
    let hand_cands: Vec<CardId> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, _)| is_blast_material(ctx, DnaSource::Hand(*index)))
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
        .filter(|(index, _)| is_blast_material(ctx, DnaSource::Hand(*index)))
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
    // "Trash the top card of your opponent's security stack" — skipped if they have none (Q3707: the
    // immunity below is independent and still lands).
    if ctx.game.security_len(opp) > 0 {
        ops.push(Op::TrashSecurityTop { player: opp, n: 1 });
    }
    // "and this Digimon isn't affected by your opponent's effects until the end of their turn."
    if let Some(me) = ctx.self_iid.clone() {
        ops.push(Op::GrantImmunity {
            targets: vec![me],
            immunity: Immunity::OpponentAllEffects,
            duration: until_their_turn_end(ctx),
        });
    }
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(ops_or_nothing(ops));
    }
    if ops.is_empty() {
        return dedigivolve_then_delete(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        dedigivolve_then_delete(ctx)
    }))
}

fn dedigivolve_then_delete(ctx: &Ctx) -> RunResult {
    let dedigivolves = Simultaneous::DeDigivolve {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        max: 1,
    }
    .into_ops();
    if dedigivolves.is_empty() {
        return delete_one_opponent(ctx);
    }
    Ok(Outcome::then_sequence(dedigivolves, |ctx, _| {
        delete_one_opponent(ctx)
    }))
}

fn delete_one_opponent(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX6-011",
    name: "ラグナロードモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(9),
    // Standard "Red/Black Lv.6: Cost 5" — §4-24 "/" = OR → two single-colour lines (BT20-060 idiom).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // DNA "Red Lv.6 + black Lv.6: Cost 0" — a fixed colour PAIR (the matcher tries both orderings).
    blast_dna: Some(["デュランダモン", "ブリウエルドラモン"]),
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Black),
            level: Some(6),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::UNIQUE, crate::TypeTrait::LEGEND_ARMS],
    also_named: &["ラグナロードモン"],
    properties: &[Property::Raid, Property::Reboot, Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast DNA Digivolve ([Durandamon] + [BryweLudramon])＞ (1 of your specified Digimon and 1 specified card in the hand may DNA digivolve into this card.)",
                "{手札}【カウンター】≪ブラストジョグレス《「デュランダモン」+「ブリウエルドラモン」》≫（指定の自分のデジモン1体と手札の指定のカード1枚で、このカードにジョグレス進化できる）",
                "［手牌］【反擊】《BLAST合體進化《「杜蘭達獸」+「布利維路德獸」》》（以我方1隻指定的數碼寶貝和手牌中1張指定的卡片，可以合體進化成這張卡片）",
                "[手牌]【反击】《突风合步<“杜兰达兽”+“布利维路德龙兽”>》（可以将我方1只指定的数码宝贝和手牌中1张指定的卡牌，合步进化成此卡牌）",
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
                "[On Play] [When Digivolving] Trash the top card of your opponent's security stack, and this Digimon isn't affected by your opponent's effects until the end of their turn. Then, if DNA digivolving, ＜De-Digivolve 1＞ all of your opponent's Digimon and delete 1 of their Digimon.",
                "【登場時】【進化時】相手のセキュリティを上から1枚破棄し、相手のターン終了まで、このデジモンは相手の効果を受けない。その後、ジョグレス進化していたなら、相手のデジモン全てを≪退化1≫し、相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】從對方安全區最上面廢除1張卡片，在對方回合結束前，此數碼寶貝不受對方的效果影響。之後，若進行合體進化，將對方全數數碼寶貝《退化1》，並消滅對方1隻數碼寶貝。",
                "【登场时】【进化时】丢弃对方安防区最上方的1张卡牌，且直到对方的回合结束为止，此数码宝贝不受到对方的效果影响。此后，若进行了合步进化，则将对方所有的数码宝贝《退化1》，并消灭对方的1只数码宝贝。",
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

    // Red Lv.6 [Durandamon] — a DNA / Blast field-or-hand material.
    static DURANDAMON: CardDef = CardDef {
        number: "T-DURA",
        name: "デュランダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Black Lv.6 [BryweLudramon] — the other DNA / Blast material.
    static BRYWE: CardDef = CardDef {
        number: "T-BRYW",
        name: "ブリウエルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with a digivolution card under it (so ＜De-Digivolve 1＞ has something to trash).
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Oppmon6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppmon5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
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
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn ace_alias_overflow_dna_and_raid_reboot() {
        assert!(
            CARD.properties.contains(&Property::Overflow(5)),
            "＜Overflow (-5)＞"
        );
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(
            crate::test_name_is(&CARD, "ラグナロードモン"),
            "ACE alias (§2-3-1-4)"
        );
        assert!(crate::test_name_is(&CARD, "ラグナロードモンACE"));
        assert_eq!(CARD.dna.len(), 1, "one Red+Black DnaReq pair");
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "Red/Black = two single-colour OR lines (§4-24)"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() == 1),
            "single-colour OR lines"
        );
    }

    // effect[0] `{Hand}[Counter]` ＜Blast DNA Digivolve ([Durandamon] + [BryweLudramon])＞: during the
    // opponent's attack, fuse the field [Durandamon] with the hand [BryweLudramon] into this ACE for
    // free. The DNA-digivolve tests below reach the shared [When Digivolving] body but never this box.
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
        let reg = Registry::new(vec![&CARD, &DURANDAMON, &BRYWE, &ATTACKER, &JUNK]);
        let mut g = base();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.memory = -3; // §16-16: the memory sits on the TURN player's (p1's) side
        g.players[0].battle.push(inst(1, &["T-DURA"])); // the field [Durandamon] source
        g.players[0].hand = vec!["EX6-011".into(), "T-BRYW".into()]; // the ACE + the hand material
        g.players[0].security = vec![SecCard::down("T-JUNK".into())]; // 1 check → 1 counter window
        g.players[1].battle.push(inst(20, &["T-ATK"]));
        g.players[1].security = vec![SecCard::down("T-JUNK".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(crate::cards::common::dna_grouped_answer(
                    &options,
                    &groups,
                    "EX6-011",
                    &["T-DURA", "T-BRYW"],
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-011")),
            "＜Blast DNA Digivolve＞ fused the field + hand materials into RagnaLoardmon ACE"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the field [Durandamon] was consumed as DNA material"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-BRYW"),
            "the hand [BryweLudramon] left the hand"
        );
        assert_eq!(c.memory, -3, "＜Blast DNA Digivolve＞ pays no cost");
    }

    // DNA digivolve (Red [Durandamon] + Black [BryweLudramon]): trash opp top sec, immunity, then —
    // because DNA — ＜De-Digivolve 1＞ all opp + delete 1.
    #[test]
    fn dna_digivolve_trashes_sec_immunity_dedigivolve_and_delete() {
        let reg = Registry::new(vec![&CARD, &DURANDAMON, &BRYWE, &OPP6, &OPP5, &JUNK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-DURA"])); // red Lv.6 field source
        g.players[0].battle.push(inst(2, &["T-BRYW"])); // black Lv.6 field source
        g.players[0].hand = vec!["EX6-011".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()]; // §8-1-3 draw
        // Two opponent Digimon, each with a digivolution card so ＜De-Digivolve 1＞ (§16-12: trashes
        // from the TOP — the most recent digivolution) peels 1 card off the top of each.
        g.players[1].battle.push(inst(10, &["T-JUNK", "T-OPP6"]));
        g.players[1].battle.push(inst(11, &["T-OPP5", "T-OPP6"]));
        g.players[1].security = vec![
            SecCard::down("T-JUNK".into()),
            SecCard::down("T-JUNK".into()),
        ];
        let opp_sec_before = g.players[1].security.len();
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
                // The delete pick: choose the level-6 opponent Digimon (iid 10).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert_eq!(e.game().players[1].security.len(), opp_sec_before - 1);
                    assert_eq!(e.game().players[1].battle[0].stack().len(), 1);
                    assert_eq!(e.game().players[1].battle[1].stack().len(), 1);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Fused into RagnaLoardmon ACE.
        let ace = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX6-011"))
            .expect("DNA digivolved into RagnaLoardmon ACE");
        // Opponent top security trashed.
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before - 1,
            "opp top security trashed"
        );
        // The chosen delete target (iid 10) is gone; the other opponent Digimon (iid 11) survives,
        // but had 1 card de-digivolved off the TOP (T-OPP6 trashed → stack now just its base T-OPP5).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "delete 1 of their Digimon"
        );
        let survivor = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("iid 11 survives");
        assert_eq!(
            survivor.stack(),
            vec!["T-OPP5".to_string()],
            "＜De-Digivolve 1＞ trashed its TOP card"
        );
        // Immunity buff on the ACE (OpponentAllEffects).
        let mods = crate::collect_modifiers(c, &reg, ace.iid);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "isn't affected by opponent effects"
        );
    }

    // [On Play] WITHOUT DNA (a plain hard play): trash opp top sec + immunity, but NO
    // ＜De-Digivolve＞ / delete (the DNA gate).
    #[test]
    fn non_dna_play_only_trashes_sec_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &OPP6, &JUNK]);
        let mut g = base();
        g.memory = 9;
        g.players[0].hand = vec!["EX6-011".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-JUNK", "T-OPP6"]));
        g.players[1].security = vec![SecCard::down("T-JUNK".into())];
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before - 1,
            "opp top sec still trashed on a plain play"
        );
        // No delete / de-digivolve: the opponent Digimon survives with its under card intact.
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives");
        assert_eq!(
            opp.stack(),
            vec!["T-JUNK".to_string(), "T-OPP6".to_string()],
            "no ＜De-Digivolve＞ on a non-DNA play"
        );
    }

    // Q3707: the immunity lands even with 0 opponent security (trash-step skipped, immunity independent).
    #[test]
    fn immunity_lands_with_zero_opponent_security() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = base();
        g.memory = 9;
        g.players[0].hand = vec!["EX6-011".into()];
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[1].security = vec![]; // 0 security
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let ace = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX6-011"))
            .expect("played RagnaLoardmon ACE");
        let mods = crate::collect_modifiers(c, &reg, ace.iid);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "Q3707: immunity applies even with 0 opponent security"
        );
    }
}
