//! EX12-017 WarGreymon.
//! digimon; red, black; play cost 12; level 6; DP 12000.
//! Traits: Dragonkin, ME, VB.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve:
//! red/black Lv.5: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name or w/[ME]/[VB] trait: Cost 3[DNA Digivolve] Red/yellow Lv.5 + black/purple Lv.5: Cost 0
//! ＜Security A. +1＞ ＜Decode (Lv.5 or lower w/[Agumon]/[Greymon] in name or w/[ME]/[VB] trait)＞[On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, delete 1 of your opponent's lowest DP Digimon.[Counter] [Once Per Turn] 2 of your Digimon may DNA digivolve into [Omnimon] or an [ME] or [VB] trait Digimon card in the hand. Then, you may change the attack target to 1 of your Digimon.
//! [Special Play Condition] Assembly -6: Lv.5 × Lv.4 × Lv.3, all w/[Agumon]/[Greymon] in name or w/[ME]/[VB] trait
//! Inherited:
//! None.
//! Security:
//! None.

use crate::card_query::catalog::ex12_017 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_017::RETARGET_PICK;

use crate::decision::prompt::catalog::ex12_017::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::ex12_017::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex12_017::LOWEST_PICK;
/// The shared spec: [Agumon]/[Greymon] in name (contains, alias-aware) OR the [ME]/[VB] trait.
fn agumon_greymon_me_vb(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
        || query::PRINTED_2.matches(&d)
        || (crate::card_query::catalog::ex12_017::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_017::TRAIT_EXACT_2.matches(&d))
}

/// ＜Decode (Lv.5 or lower w/[Agumon]/[Greymon] in name or w/[ME]/[VB] trait)＞.
static DEC: DecodeSpec = DecodeSpec {
    level: Some(5),
    level_or_lower: true,
    is: Some(agumon_greymon_me_vb),
    ..DecodeSpec::EMPTY
};

/// The three Assembly slots (Q6743: EACH placed card carries its level + the name/trait spec).
fn assembly_lv5(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(5) && agumon_greymon_me_vb(d)
}
fn assembly_lv4(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(4) && agumon_greymon_me_vb(d)
}
fn assembly_lv3(d: LiveCard<'_>) -> bool {
    d.printed_level().equal_to(3) && agumon_greymon_me_vb(d)
}

/// Whether the pair `(a, b)` satisfies one of `into`'s printed `[DNA Digivolve]` lines, in
/// either ordering — printed colours/levels (the EX12-003 pre-check shape; the executor
/// re-validates with the full effective view).
fn dna_pair_ok(into: LiveCard<'_>, a: &impl CardFacts, b: &impl CardFacts) -> bool {
    fn side(spec: &DnaSourceSpec, d: &impl CardFacts) -> bool {
        spec.color.is_none_or(|c| d.has_color(c)) && spec.level.is_none_or(|l| d.is_level(l))
    }
    into.dna()
        .iter()
        .any(|r| (side(&r.left, a) && side(&r.right, b)) || (side(&r.left, b) && side(&r.right, a)))
}

/// The battle-area live top of `iid`.
fn top_def<'g>(ctx: &'g Ctx, iid: Iid) -> Option<FieldCard<'g>> {
    top_card_def(ctx.game, ctx.registry, iid)
}

/// The `delete_one_lowest_opponent` metric: the target's current DP, existence preserved. Ruling 57
/// invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP at all, so it neither sets nor
/// ties the DP extreme — `NoDP` is not `DP(0)`.
fn dp_metric(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    ctx.dp(&iid)
}

/// box1 (`[On Play]`/`[When Digivolving]`/`[When Attacking]`, one OPT key): ＜De-Digivolve 2＞
/// 1 opponent Digimon, then delete 1 of their lowest-DP Digimon.
fn dedigivolve_then_delete_lowest(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? else {
        return delete_one_lowest_opponent(ctx, dp_metric, &LOWEST_PICK);
    };
    // "Then, delete 1 of your opponent's lowest DP Digimon." — mandatory, and read on the board
    // the ＜De-Digivolve 2＞ left: the lower-DP top it surfaces can be the new lowest (Q4085's
    // timing, one step out — the first clause's effect on DP is in force for the second).
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid: t, max: 2 }],
        move |ctx, _applied| delete_one_lowest_opponent(ctx, dp_metric, &LOWEST_PICK),
    ))
}

/// box2 `[Counter][OPT]`: optional DNA (with the retarget rider on the result), or — when the
/// DNA half is declined/unavailable (Q6746) — the standalone attack retarget.
fn counter_dna_or_retarget(ctx: &Ctx) -> RunResult {
    let retarget = |ctx: &Ctx| -> RunResult {
        if ctx.game.current_attack().is_none() {
            return Ok(Outcome::Nothing);
        }
        let targets = ctx.all_digimons(Filter::your_digimon());
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(
            match ctx
                .pick_from_iids_prompt(targets, 0, 1, &RETARGET_PICK)?
                .first()
                .cloned()
            {
                Some(iid) => Outcome::Sequence(vec![Op::SwitchAttackTarget {
                    target: AttackTarget::Digimon(iid),
                }]),
                None => Outcome::Nothing,
            },
        )
    };
    let yours = ctx.all_digimons(Filter::your_digimon());
    let mut cands: Vec<(usize, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            let Some(d) = ctx.registry.get(c) else {
                continue;
            };
            // "[Omnimon]" is a §2-3-1-2 bare-bracket name (exact, alias-aware) — Q6724-family:
            // only [DNA Digivolve]-printing cards qualify.
            if d.printed_card_type() != CardType::Digimon
                || d.dna().is_empty()
                || !(query::NAME_EXACT_OMNIMON.matches(&d)
                    || (crate::card_query::catalog::ex12_017::TRAIT_EXACT_1.matches(&d)
                        || crate::card_query::catalog::ex12_017::TRAIT_EXACT_2.matches(&d)))
            {
                continue;
            }
            cands.push((i, c.clone()));
        }
    }
    // Per-target legal pairs (Q6725: reqs are never waived) — the window's `valid` predicate,
    // so the combos only ever offer a hand target together with a jointly-legal source pair.
    let target_def = |t: usize| -> Option<LiveCard<'static>> {
        cands.get(t).and_then(|(_, c)| ctx.registry.get(c))
    };
    let set_ok = |t: usize, a: &DnaSourceCand, b: &DnaSourceCand| -> bool {
        let (DnaSourceCand::Field(a), DnaSourceCand::Field(b)) = (a, b) else {
            return false;
        };
        target_def(t).is_some_and(|d| {
            top_def(ctx, a.clone())
                .zip(top_def(ctx, b.clone()))
                .is_some_and(|(ad, bd)| dna_pair_ok(d, &ad, &bd))
        })
    };
    let any_set = (0..cands.len()).any(|t| {
        yours.iter().any(|a| {
            yours.iter().any(|b| {
                b != a
                    && set_ok(
                        t,
                        &DnaSourceCand::Field(a.clone()),
                        &DnaSourceCand::Field(b.clone()),
                    )
            })
        })
    });
    if any_set
        && let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: cands.clone(),
            },
            DnaSourceSlots::optional_pool(yours.clone()),
            Some(&set_ok),
            &DNA_SET_PROMPT,
        )?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            }],
            move |ctx, _| retarget(ctx),
        ));
    }
    // Q6746: "Then, you may change the attack target …" stands alone without the DNA.
    retarget(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-017",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::ME,
        crate::TypeTrait::VB,
    ],
    digivolve: &[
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
        // SDC "Lv.5 w/[Greymon] in name: Cost 3" (name-contains, no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.5 w/[ME] trait: Cost 3".
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ME"],
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.5 w/[VB] trait: Cost 3".
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["VB"],
            ..DigivolveReq::EMPTY
        },
    ],
    // "[DNA Digivolve] Red/yellow Lv.5 + black/purple Lv.5: Cost 0" — a single OR-colour side
    // isn't expressible in `DnaSourceSpec` (one `Option<Color>`), so the 4 left×right colour
    // combos are enumerated (the EX9-045 convention; both orderings are tried per req).
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            cost: 0,
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: None,
                is: assembly_lv5,
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: assembly_lv4,
                count: 1,
            },
            AssemblySlot {
                level: None,
                is: assembly_lv3,
                count: 1,
            },
        ]),
        distinct_names: false,
    }),
    properties: &[Property::SecurityAttack(1), Property::Decode { spec: &DEC }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, delete 1 of your opponent's lowest DP Digimon.",
                "【登場時】【進化時】【アタック時】[ターン1回]相手のデジモン1体を≪退化2≫。その後、最もDPの低い相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化2》。之後，消滅對方1隻DP值最低的數碼寶貝。",
                "【登场时】【进化时】【攻击时】[每回合1次]将对方的1只数码宝贝《退化2》。此后，消灭对方1只DP最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Counter] [Once Per Turn]",
                "【カウンター】[ターン1回]",
                "【反擊】［每回合1次］",
                "【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[Counter] [Once Per Turn] 2 of your Digimon may DNA digivolve into [Omnimon] or an [ME] or [VB] trait Digimon card in the hand. Then, you may change the attack target to 1 of your Digimon.",
                "【カウンター】[ターン1回]自分のデジモン2体で手札の「オメガモン」か特徴「ME」/「VB」を持つデジモンカードにジョグレス進化できる。その後、アタックの対象を自分のデジモン1体に変更できる。",
                "【反擊】［每回合1次］可將我方2隻數碼寶貝合體進化成手牌中的「奧米加獸」或擁有「ME」/「VB」特徵的數碼寶貝卡。之後，可將攻擊對象變更為我方1隻數碼寶貝。",
                "【反击】[每回合1次]可以将我方2只数码宝贝合步进化成手牌中的“奥米加兽”或拥有“ME”/“VB”特征的数码宝贝卡牌。此后，可以将攻击对象变更为我方的1只数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| dedigivolve_then_delete_lowest(ctx),
            },
        ),
        Effect::new(
            When::Counter,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| counter_dna_or_retarget(ctx),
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

    static UNDER: CardDef = CardDef {
        number: "T-U17",
        name: "T-U17",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-M17",
        name: "T-M17",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-L17",
        name: "T-L17",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The two counter-DNA sources: a red Lv.5 and a black Lv.5.
    static R5: CardDef = CardDef {
        number: "T-R517",
        name: "T-R517",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static B5: CardDef = CardDef {
        number: "T-B517",
        name: "T-B517",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // The counter-DNA hand target ([Omnimon] by exact name; red Lv.5 + black Lv.5, cost 0).
    static OMNI: CardDef = CardDef {
        number: "T-OMNI17",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // The opponent attacker (5000 DP — loses any retargeted battle here).
    static ATK: CardDef = CardDef {
        number: "T-ATK17",
        name: "T-ATK17",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SM: CardDef = CardDef {
        number: "T-SM17",
        name: "T-SM17",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &UNDER, &MID, &LOW, &R5, &B5, &OMNI, &ATK, &SM])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 12;
        g.next_iid = 100;
        g
    }

    // [On Play]: ＜De-Digivolve 2＞ the stacked Digimon, delete the lowest-DP one.
    #[test]
    fn on_play_dedigivolves_and_deletes_lowest() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-017".into()];
        g.players[1].battle.push(inst(10, &["T-U17", "T-M17"]));
        g.players[1].battle.push(inst(11, &["T-L17"])); // 2000 DP: the unique lowest
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the ＜De-Digivolve 2＞ pick pauses"
        );
        // The lowest (iid 11) is unique → no tie pick follows.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-U17"],
            "＜De-Digivolve 2＞ stops at the last card (§16-10-4)"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-M17"));
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the lowest-DP Digimon was deleted"
        );
    }

    // Q4085's timing, mirrored: the first clause's effect on DP is in force when the second reads
    // it. ＜De-Digivolve 2＞ peels the 7000 top off iid 10, surfacing a 2000 base — so iid 10 is
    // the lowest when the delete looks, not the 3000-DP iid 11 that was lowest before.
    #[test]
    fn the_de_digivolve_decides_which_digimon_is_the_lowest() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-017".into()];
        g.players[1].battle.push(inst(10, &["T-L17", "T-M17"])); // 7000 now, 2000 once peeled
        g.players[1].battle.push(inst(11, &["T-U17"])); // 3000: the lowest BEFORE the effect
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // The post-peel lowest (iid 10 at 2000) is unique → no tie pick follows.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Digimon the ＜De-Digivolve 2＞ made lowest is the one deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the pre-effect lowest survives"
        );
    }

    // [Counter]: DNA the two Lv.5s into [Omnimon], then the rider re-aims the attack onto the
    // result — the 5000-DP attacker loses to the 15000-DP Omnimon; the original target lives.
    #[test]
    fn counter_dna_then_retargets_onto_the_result() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX12-017"])); // the [Counter] holder
        g.players[0].battle.push(inst(2, &["T-R517"]));
        g.players[0].battle.push(inst(3, &["T-B517"]));
        let mut sus = inst(4, &["T-SM17"]);
        sus.suspended = true;
        g.players[0].battle.push(sus); // the declared target
        g.players[0].hand = vec!["T-OMNI17".into()];
        g.players[0].deck = vec!["T-SM17".into(); 4]; // the §8-2-3 DNA draw
        g.players[1].battle.push(inst(10, &["T-ATK17"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(4),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the counter offer pauses");
        // §11-3 counter choice: Indices[0] = activate the sole field [Counter].
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // DNA gate
        // The one DNA window: combos prune the pool to the legal red/blue Lv.5 pair, so the
        // options are [T-OMNI17, T-R517, T-B517] — pick the whole set.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::AwaitDecision
        );
        // `Outcome::then_sequence` reaches the rider only after the DNA has produced iid 100.
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        // The rider pick includes the fresh DNA result: re-aim onto the new Omnimon.
        let mut r = e.answer_choice(Answer::Iids(vec![100]));
        let mut steps = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            steps += 1;
            assert!(steps <= 8, "counter attack follow-ups did not settle");
            r = match e
                .decision()
                .expect("counter attack follow-up")
                .kind
                .selection_kind()
                .clone()
            {
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected counter attack follow-up: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 4),
            "the original target survived (the attack was re-aimed)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2)
                && !c.players[0].battle.iter().any(|i| i.iid == 3),
            "both DNA sources were consumed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the battle against the 15000-DP DNA result"
        );
    }

    // Q6746: with no DNA candidates at all, the [Counter] still offers the standalone retarget.
    #[test]
    fn counter_retarget_works_without_dna() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX12-017"])); // 12000 DP
        let mut sus = inst(4, &["T-SM17"]);
        sus.suspended = true;
        g.players[0].battle.push(sus);
        g.players[1].battle.push(inst(10, &["T-ATK17"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(4),
        });
        assert_eq!(r, StepResult::AwaitDecision, "the counter offer pauses");
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // No DNA candidates → the first card decision is the RETARGET gate (Q6746).
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![1])); // re-aim onto WarGreymon itself
        let mut steps = 0;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            steps += 1;
            assert!(steps <= 8, "counter attack follow-ups did not settle");
            r = match e
                .decision()
                .expect("counter attack follow-up")
                .kind
                .selection_kind()
                .clone()
            {
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected counter attack follow-up: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 4),
            "the original target survived"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the re-aimed battle against 12000 DP"
        );
    }

    #[test]
    fn data_lines_and_specs() {
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "Red + Black colour lines + the Greymon-name / ME / VB SDC lines"
        );
        assert_eq!(CARD.dna.len(), 4, "the 4 enumerated OR-colour DNA combos");
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        let asm = CARD.assembly.as_ref().expect("Assembly -6");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 6);
        assert_eq!(slots.len(), 3, "Lv.5 × Lv.4 × Lv.3");
        // Q6743: each slot's pred carries its exact level AND the name/trait spec.
        static GREY5: CardDef = CardDef {
            number: "T-GREY517",
            name: "メタルグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        assert!(assembly_lv5(LiveCard::loose(&GREY5)));
        assert!(
            !assembly_lv4(LiveCard::loose(&GREY5)),
            "wrong level for the Lv.4 slot"
        );
        assert!(
            !assembly_lv5(LiveCard::loose(&R5)),
            "no name/trait match — spec applies per card"
        );
        // The DNA pre-check accepts red+black and rejects two same-side colours.
        assert!(dna_pair_ok(LiveCard::loose(&OMNI), &R5, &B5));
        assert!(
            dna_pair_ok(LiveCard::loose(&OMNI), &B5, &R5),
            "orderings both tried"
        );
        assert!(!dna_pair_ok(LiveCard::loose(&OMNI), &R5, &R5));
    }
}
