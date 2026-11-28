//! AD1-009 BlitzGreymon.
//! digimon; red, black; play cost 12; level 6; DP 12000.
//! Traits: Cyborg, ADVENTURE.
//! Form: Mega. Attribute: Virus.
//! Digivolve:
//! red/black Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name or w/[ADVENTURE] trait: Cost 3
//! ＜Alliance＞ ＜Piercing＞ ＜Blocker＞[On Play] [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, until your opponent's turn ends, their Digimon's effects don't affect this Digimon and 1 of your Digimon with [Garurumon] in its name.[End of Your Turn] 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand. Then, 1 of your Digimon may attack.
//! [Special Play Condition] Assembly -4: [MetalGreymon: Alterous Mode]×[Greymon]
//! Inherited:
//! ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! Security:
//! None.

use crate::card_query::catalog::ad1_009 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_009::ATTACKER_PICK;

use crate::decision::prompt::catalog::ad1_009::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::ad1_009::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ad1_009::GARURUMON_IMMUNITY_PICK;
/// Assembly slot 1: the EXACT card name [MetalGreymon: Alterous Mode] (§2-3-1-2 bare bracket).
fn slot_metalgreymon_alterous(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}
/// Assembly slot 2: the EXACT card name [Greymon] — NOT a name-contains (WarGreymon etc. don't fill it).
fn slot_greymon(d: LiveCard<'_>) -> bool {
    query::PRINTED_2.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 3＞ 1 opponent Digimon. Then (sequencing —
/// runs even when the de-digivolve had no target), until your opponent's turn ends, their
/// Digimon's effects don't affect this Digimon and 1 of your [Garurumon]-named Digimon.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve { iid: t, max: 3 });
    }
    if ops.is_empty() {
        return grant_after_dedigivolve(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        grant_after_dedigivolve(ctx)
    }))
}

fn grant_after_dedigivolve(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // One grant op covers self + the mandatory (skipped-when-none) [Garurumon]-name pick.
    let mut targets: Vec<Iid> = Vec::new();
    if let Some(me) = ctx.self_iid.clone() {
        targets.push(me);
    }
    if let Some(garu) = ctx.pick_digimon_prompt(
        Filter::your_digimon().matches_name(&query::NAME_CONTAINS_GARURUMON),
        false,
        &GARURUMON_IMMUNITY_PICK,
    )? && !targets.contains(&garu)
    {
        targets.push(garu);
    }
    if !targets.is_empty() {
        // "until your opponent's turn ends": granted on your own turn that's the NEXT turn's
        // end (`UntilNextTurn`); fired during the opponent's turn it's the CURRENT turn's end.
        let duration = if ctx.game.turn() == ctx.controller {
            Duration::UntilNextTurn
        } else {
            Duration::ThisTurn
        };
        ops.push(Op::GrantImmunity {
            targets,
            immunity: Immunity::OpponentDigimonEffects,
            duration,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// A hand card named "Omnimon Alter-S" (alias-aware) that has a `DnaReq` (the DNA target).
fn is_omnimon_alter_s(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && !d.dna().is_empty()
        && query::NAME_EXACT_2.matches(&d)
}

/// `[End of Your Turn]` (Q6075: two INDEPENDENT halves — the EX9-013 twin): (a) 2 of your Digimon
/// MAY DNA digivolve into [Omnimon Alter-S] in the hand; (b) THEN 1 of your Digimon may attack
/// (Q6074: the DNA result is a legal attacker). The attack half runs even if the DNA half is
/// declined.
fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    // ── half (a): 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in hand ──
    let yours = ctx.all_digimons(Filter::your_digimon());
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_omnimon_alter_s))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if yours.len() >= 2 && !hand_cands.is_empty() {
        // A single named target: the first Omnimon Alter-S in hand (copies of one card number
        // are interchangeable for a by-name reference),
        // shown as the preselected sole-option target group of the one DNA window.
        if let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands,
            },
            DnaSourceSlots::optional_pool(yours.clone()),
            None,
            &DNA_SET_PROMPT,
        )? {
            // Half (b) runs in the continuation, on the board the fusion really left.
            // `Op::DnaDigivolve` reports no iid and a failed re-validation leaves no new instance,
            // so there is nothing to forecast: the attacker pool IS the post-fusion board (which
            // already excludes the two consumed sources and includes the result, Q6074).
            return Ok(Outcome::then_sequence(
                vec![Op::DnaDigivolve {
                    hand_idx,
                    sources,
                    then: None,
                }],
                |ctx, _applied| attack_half(ctx),
            ));
        }
    }
    attack_half(ctx)
}

/// Half (b): "THEN 1 of your Digimon may attack" — a labeled gate then a named pick over the LIVE
/// board (after half (a), so the DNA result is an ordinary candidate and the consumed sources are
/// gone). Runs whether or not half (a) happened (Q6075: the halves are independent).
fn attack_half(ctx: &Ctx) -> RunResult {
    let pool: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect();
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(pool, 0, 1, &ATTACKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Any,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-009",
    name: "ブリッツグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Red],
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
        // [Special Digivolution Condition] Lv.5 w/[Greymon] in name: Cost 3 (name-contains, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[ADVENTURE] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["アドベンチャー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::ADVENTURE],
    // [Special Play Condition] Assembly -4: [MetalGreymon: Alterous Mode]×[Greymon] (§7-3-1,
    // two exact-name slots).
    assembly: Some(AssemblyReq {
        discount: 4,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                is: slot_metalgreymon_alterous,
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: slot_greymon,
                count: 1,
            },
        ]),
        distinct_names: false,
    }),
    properties: &[Property::Alliance, Property::Piercing, Property::Blocker],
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
                "[On Play] [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, until your opponent's turn ends, their Digimon's effects don't affect this Digimon and 1 of your Digimon with [Garurumon] in its name.",
                "【登場時】【進化時】相手のデジモン1体を≪退化3≫。その後、相手のターン終了まで、このデジモンと名称に「ガルルモン」を含む自分のデジモン1体は相手のデジモンの効果を受けない。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化3》。之後，在對方回合結束前，此數碼寶貝和我方1隻名稱包含「加魯魯獸」的數碼寶貝不受對方數碼寶貝的效果影響。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化3》。此后，直到对方的回合结束为止，此数码宝贝和我方1只名称中包含“加鲁鲁兽”的数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand. Then, 1 of your Digimon may attack.",
                "【自分のターン終了時】自分のデジモン2体で手札の「オメガモン Alter-S」にジョグレス進化できる。その後、自分のデジモン1体でアタックできる。",
                "【我方回合結束時】可將我方2隻數碼寶貝合體進化成手牌中的「奧米加獸 Alter-S」。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合结束时】可以将我方2只数码宝贝合步进化成手牌中的“奥米加兽 Alter-S”。此后，可以用我方的1只数码宝贝进行攻击。",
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
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Garurumon]-named ally (the immunity's second target).
    static GARU: CardDef = CardDef {
        number: "T-GARU",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Two DNA materials (red Lv.6 + blue Lv.6) and a DNA-capable [Omnimon Alter-S] hand card.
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
    // The two exact-name Assembly materials + a near-miss name.
    static MGAM: CardDef = CardDef {
        number: "T-MGAM",
        name: "メタルグレイモン：アルタラウスモード",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREY: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WARGREY: CardDef = CardDef {
        number: "T-WGREY",
        name: "ウォーグレイモン",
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
    fn printed_shape() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 12000);
        assert_eq!(CARD.play_cost, 12);
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::Blocker));
        // Two OR-lines (Red, Black) + a name-contains SDC line + an [ADVENTURE]-trait SDC line.
        assert_eq!(CARD.digivolve.len(), 4);
        assert_eq!(CARD.digivolve[2].name, Some("グレイモン"));
        assert_eq!(CARD.digivolve[3].traits, &["アドベンチャー"]);
        // Assembly -4: two EXACT-name slots (a name-contains match must NOT fill them).
        let asm = CARD.assembly.as_ref().expect("Assembly -4");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 4);
        assert_eq!(slots.len(), 2);
        assert!((slots[0].is)(LiveCard::loose(&MGAM)));
        assert!(
            !(slots[0].is)(LiveCard::loose(&GREY)),
            "slot 1 wants the Alterous Mode"
        );
        assert!((slots[1].is)(LiveCard::loose(&GREY)));
        assert!(
            !(slots[1].is)(LiveCard::loose(&WARGREY)),
            "[Greymon] is the exact name — WarGreymon does not fill it"
        );
        assert!(
            !(slots[1].is)(LiveCard::loose(&MGAM)),
            "the Alterous Mode is not the exact [Greymon] either"
        );
    }

    // [On Play]: ＜De-Digivolve 3＞ the chosen opponent, then ONE immunity grant covers BOTH this
    // Digimon and the (auto-taken single) [Garurumon]-named ally, until the opponent's turn ends.
    #[test]
    fn on_play_dedigivolves_and_grants_dual_immunity() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &GARU]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-009"]));
        g.players[0].battle.push(inst(2, &["T-GARU"])); // the sole [Garurumon] name
        g.players[1]
            .battle
            .push(inst(10, &["T-U", "T-U", "T-U", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"])); // a 2nd opponent forces a real pick
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.players[0].battle.retain(|i| i.iid != 1);
        g.players[0].hand = vec![CARD.number.into()];
        // Two Garurumon candidates retain a real choice after the de-digivolution.
        g.players[0].battle.push(inst(3, &["T-GARU"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_after = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&DEDIGIVOLVE_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&GARURUMON_IMMUNITY_PICK) =>
                {
                    assert_eq!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .stack(),
                        vec!["T-U".to_string()]
                    );
                    saw_after = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::ChooseDigimon { min: 0, .. } if saw_after => {
                    e.answer_choice(Answer::Iids(vec![]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_after);
        for iid in [2, 40] {
            assert!(
                crate::collect_modifiers(e.committed(), &reg, iid)
                    .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
            );
        }
    }

    // box1 [When Digivolving], run through the ENGINE (the tests above call the pure handler
    // directly, which never touches the box-coverage trace): digivolving via the SDC
    // [ADVENTURE]-trait line also fires the shared handler.
    #[test]
    fn when_digivolving_dedigivolves_and_grants_immunity_via_engine() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "T-SRC5",
            card_type: CardType::Digimon,
            // Yellow (not Red/Black): only the SDC [ADVENTURE]-trait line matches, so digivolving
            // is unambiguous (no cost-line ChooseMode pause).
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            traits: &[crate::TypeTrait::ADVENTURE],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &UNDER, &OPP, &GARU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].battle.push(inst(2, &["T-GARU"]));
        g.players[0].hand = vec!["AD1-009".into()];
        g.players[1].battle.push(inst(20, &["T-U", "T-OPP"])); // dedigivolvable (2-card stack)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![20]), // ＜De-Digivolve 3＞ the opponent
                Answer::Iids(vec![2]),  // the [Garurumon]-named ally pick
            ],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opponent still present");
        assert_eq!(
            opp.stack(),
            vec!["T-U".to_string()],
            "＜De-Digivolve 3＞ removed the top card"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("AD1-009"));
    }

    // [End of Your Turn] halves chained: DNA into the hand's Omnimon Alter-S, THEN the DNA result
    // attacks (Q6074 — the EX9-013 Q4755 twin). Half (b) runs in the continuation, over
    // the board the fusion really left, so the attacker pool is read rather than forecast.
    #[test]
    fn end_of_turn_dna_then_result_attacks() {
        let reg = Registry::new(vec![&CARD, &SRC_RED, &SRC_BLUE, &OMNI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-009"])); // the carrier
        g.players[0].battle.push(inst(2, &["T-SRCR"])); // red Lv.6 material
        g.players[0].battle.push(inst(3, &["T-SRCB"])); // blue Lv.6 material
        g.players[0].hand = vec!["T-OMNI".into()];
        let answers = [
            // The one DNA window: options [T-OMNI(target), AD1-009, T-SRCR, T-SRCB] — pick the
            // target + both Lv.6 materials.
            Answer::Indices(vec![0, 2, 3]),
            Answer::Iids(vec![40]), // the DNA result, now on the board, attacks (Q6074)
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-009".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            end_of_your_turn(&ctx).expect("no pause")
        else {
            panic!("expected the two-step DNA-then-attack shape");
        };
        assert!(
            ops.iter().any(|o| matches!(&(o), crate::OpData::DnaDigivolve {
                    hand_idx: 0,
                    sources: [expected_instance_0, expected_instance_1],
                    then: None,
                } if expected_instance_0.eq(&ctx.game.test_reference(2)) && expected_instance_1.eq(&ctx.game.test_reference(3)))),
            "DNA digivolve the two Lv.6 materials into the hand's Omnimon Alter-S, got {ops:?}"
        );
        // Step 2 sees the board the fusion left: the two materials are gone and the result (iid 40)
        // is there. The `Applied` carries no iid — `Op::DnaDigivolve` reports none — so the result is
        // found as the instance the board gained.
        let mut post = g.clone();
        post.players[0].battle.retain(|i| i.iid != 2 && i.iid != 3);
        post.players[0].battle.push(inst(40, &["T-OMNI"]));
        post.players[0].hand.clear();
        let ctx2 = Ctx::test_new(
            &post,
            &reg,
            Some(1),
            Some("AD1-009".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            1, // the DNA selection is already consumed
        );
        match then(
            &ctx2,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause")
        {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::OptionalDigimonAttack {
                        attacker: expected_instance_0,
                        end_of_turn: true,
                        ..
                    } if expected_instance_0.eq(&ctx2.game.test_reference(40)))),
                "the DNA result really on the board is the attacker, got {ops:?}"
            ),
            other => panic!("expected the attack, got {other:?}"),
        }
    }

    // The DNA digivolution did not happen (re-validation failed — the sources were gone by
    // the time the op ran), so the board gained nothing. Half (b) must not offer an attack by a
    // phantom: with the forecast it replaced, iid 40 was named before anything had taken it.
    #[test]
    fn a_dna_that_did_not_happen_offers_no_phantom_attacker() {
        let reg = Registry::new(vec![&CARD, &SRC_RED, &SRC_BLUE, &OMNI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-009"]));
        g.players[0].battle.push(inst(2, &["T-SRCR"]));
        g.players[0].battle.push(inst(3, &["T-SRCB"]));
        g.players[0].hand = vec!["T-OMNI".into()];
        let answers2 = [
            Answer::Indices(vec![0, 2, 3]), // the DNA window
            Answer::Iids(vec![40]),         // the number the old forecast handed out
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-009".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers2,
            0,
        );
        let crate::OutcomeData::ThenSequence { then, .. } =
            end_of_your_turn(&ctx).expect("no pause")
        else {
            panic!("expected the two-step DNA-then-attack shape");
        };
        // Step 2 runs on the SAME board: the fusion no-opped, so nothing was gained. The scripted
        // answer names iid 40 — the number the old forecast handed out. Reading the real board, 40
        // is not a candidate, so the pick re-asks (a pause) instead of aiming an attack at a phantom.
        let ctx2 = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-009".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers2,
            1, // the DNA selection is already consumed
        );
        match then(
            &ctx2,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        ) {
            Err(_) => {} // 40 is not among the candidates: the pick asks again
            Ok(crate::OutcomeData::Nothing) => {}
            Ok(other) => panic!(
                "iid 40 never entered — it must not be selectable as the attacker, got {other:?}"
            ),
        }
    }

    // [End of Your Turn] half (b) is INDEPENDENT (Q6075): declining the DNA half still offers the
    // attack half.
    #[test]
    fn end_of_turn_attack_half_runs_even_when_dna_declined() {
        let reg = Registry::new(vec![&CARD, &SRC_RED, &SRC_BLUE, &OMNI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-009"]));
        g.players[0].battle.push(inst(2, &["T-SRCR"])); // a Digimon that can attack
        g.players[0].battle.push(inst(3, &["T-SRCB"]));
        g.players[0].hand = vec!["T-OMNI".into()]; // present, but we decline the DNA half
        let answers = [
            Answer::Indices(vec![]), // decline the DNA selection
            Answer::Iids(vec![2]),   // pick iid 2 to attack
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-009".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            0,
        );
        match end_of_your_turn(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::DnaDigivolve { .. })),
                    "the DNA half was declined"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(&(o), crate::OpData::OptionalDigimonAttack {
                            attacker: expected_instance_0,
                            end_of_turn: true,
                            ..
                        } if expected_instance_0.eq(&ctx.game.test_reference(2)))),
                    "the attack half still queues an optional end-of-turn attack, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // box2 [End of Your Turn], run through the ENGINE (the tests above call the pure handler
    // directly): DNA the two Lv.6 materials into the hand's Omnimon Alter-S, then the actual
    // DNA result attacks.
    #[test]
    fn end_of_turn_dna_then_attack_via_engine() {
        let reg = Registry::new(vec![&CARD, &SRC_RED, &SRC_BLUE, &OMNI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0; // passes hands to open the [End of Your Turn] window
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["AD1-009"]));
        g.players[0].battle.push(inst(2, &["T-SRCR"]));
        g.players[0].battle.push(inst(3, &["T-SRCB"]));
        g.players[0].hand = vec!["T-OMNI".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Bool(true),             // the DNA gate
                Answer::Indices(vec![0, 2, 3]), // the target + both Lv.6 materials
                Answer::Bool(true),             // the attack gate
                Answer::Iids(vec![40]),         // the actual DNA result attacks
                Answer::Number(1),              // ChooseMode: attack the player (no opp Digimon)
            ],
        );
        let c = e.committed();
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-OMNI"))
            .expect("the DNA result is on the field");
        assert!(
            dna.suspended,
            "the DNA result attacked (suspended after declaring)"
        );
    }

    // Assembly -4 (engine-driven): play from hand placing the two exact-name trash materials
    // underneath, paying 12 − 4 = 8.
    #[test]
    fn assembly_places_two_exact_name_materials_and_discounts() {
        let reg = Registry::new(vec![&CARD, &MGAM, &GREY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // pay 8 → 2 (keep the turn alive: an EndOfTurn here would re-enter box2)
        g.next_iid = 40;
        g.players[0].hand = vec!["AD1-009".into()];
        g.players[0].trash = vec!["T-MGAM".into(), "T-GREY".into()];
        let mut e = Engine::new(g, &reg);
        // No opponent Digimon (the ＜De-Digivolve 3＞ pick is skipped) and no [Garurumon] ally
        // (the immunity lands on self alone) → the play resolves without a pause.
        assert_eq!(
            e.act(Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![0, 1],
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let inst0 = c.players[0].battle.first().expect("BlitzGreymon landed");
        assert_eq!(inst0.stack_top().map(String::as_str), Some("AD1-009"));
        assert_eq!(inst0.stack().len(), 3, "both materials placed underneath");
        assert!(inst0.stack().contains(&"T-MGAM".to_string()));
        assert!(inst0.stack().contains(&"T-GREY".to_string()));
        assert!(
            c.players[0].trash.is_empty(),
            "the materials left the trash"
        );
        assert_eq!(c.memory, 2, "play cost 12 − 4 = 8 paid (10 − 8 = 2)");
    }

    // Inherited ＜Security A. +1＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["AD1-009", "T-OPP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }
}
