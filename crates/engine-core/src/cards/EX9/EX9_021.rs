//! EX9-021 Omnimon Alter-S（オメガモン Alter-S） — Blue/White/Red Digimon, Lv.7, DP 15000, play cost 15, Mega,
//! Holy Warrior/DM/Ver.1/Ver.2, Virus.
//! Digivolve: Blue+Red cost 5 from Lv.6.  [Special Digivolution Condition] Lv.6 w/[DM]: Cost 5.
//! [DNA Digivolve] Blue Lv.6 + red Lv.6: Cost 0 (digivolve unsuspended with the 2 stacked).
//! Effect: [When Digivolving] If DNA digivolving, your opponent's Digimon's effects don't affect this
//!         Digimon for the turn. Then, delete all of their Digimon with the highest level.
//!         [End of Attack] You may play 1 card with [Greymon] in its name or the [Ver.1] trait and 1
//!         card with [Garurumon] in its name or the [Ver.2] trait from this Digimon's digivolution
//!         cards without paying the costs. If this effect played, place this Digimon as your top
//!         security card.
//! Q&A: Q4764, Q4765, Q4766, Q4767.

use crate::card_query::catalog::ex9_021 as query;
use crate::cards::prelude::*;

fn is_greymon_or_ver1(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GREYMON.matches(&d)
        || crate::card_query::catalog::ex9_021::TRAIT_EXACT_1.matches(&d)
}
fn is_garurumon_or_ver2(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_GARURUMON.matches(&d)
        || crate::card_query::catalog::ex9_021::TRAIT_EXACT_2.matches(&d)
}

use crate::decision::prompt::catalog::ex9_021::PICK_G1;
use crate::decision::prompt::catalog::ex9_021::PICK_G2;
use crate::decision::prompt::catalog::ex9_021::PLAY_GATE;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let is_dna = matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. });
    if is_dna {
        // "your opponent's Digimon's effects don't affect this Digimon for the turn" (Q4768).
        return Ok(Outcome::then_sequence(
            vec![Op::GrantImmunity {
                targets: vec![me],
                immunity: Immunity::OpponentDigimonEffects,
                duration: Duration::ThisTurn,
            }],
            |ctx, _| delete_highest(ctx),
        ));
    }
    delete_highest(ctx)
}

fn delete_highest(ctx: &Ctx) -> RunResult {
    // Q4764: this tail runs regardless of the DNA gate.
    let mut ops: Vec<Op> = Vec::new();
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    let highest = CardNumber::highest(opp.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));
    let hl = highest;
    if hl.exists() {
        let mut batch_targets = Vec::new();
        for iid in &opp {
            if top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                == hl
            {
                batch_targets.push(iid.clone());
            }
        }
        ops.extend(
            Simultaneous::Delete {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// The digivolution-card indices (below the top) whose card matches `pred`.
fn under_matching(ctx: &Ctx, me: Iid, pred: fn(LiveCard<'_>) -> bool) -> Vec<(usize, CardId)> {
    let Some(inst) = ctx.game.instance(&me) else {
        return Vec::new();
    };
    inst.under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| pred(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect()
}

fn end_of_attack(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let g1 = under_matching(ctx, me.clone(), is_greymon_or_ver1);
    let g2 = under_matching(ctx, me.clone(), is_garurumon_or_ver2);
    if g1.is_empty() && g2.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // Q4766/4767: play WHENEVER POSSIBLE — one of each category if available, disjoint stack indices.
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_groups_prompt(
                &me,
                &[
                    (&PICK_G1, is_greymon_or_ver1),
                    (&PICK_G2, is_garurumon_or_ver2),
                ],
                &PLAY_GATE,
            ),
        )?;
        let mut plays: Vec<_> = picks
            .into_iter()
            .map(|card| {
                (
                    card.position(),
                    Op::PlayUnderCardAsDigimon {
                        card,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                    },
                )
            })
            .collect();
        if plays.is_empty() {
            return Ok(Outcome::Nothing);
        }
        // Removing lower stack slots first keeps every selected pre-effect index valid.
        plays.sort_by_key(|(idx, _)| std::cmp::Reverse(*idx));
        Ok(Outcome::then_sequence(
            plays.into_iter().map(|(_, op)| op).collect(),
            move |_ctx, applied| {
                Ok(if applied.played().is_empty() {
                    Outcome::Nothing
                } else {
                    Outcome::Sequence(vec![Op::FieldToSecurity {
                        iid: me,
                        top: true,
                        face_up: false,
                    }])
                })
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-021",
    name: "オメガモン Alter-S",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue, Color::White, Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    // Printed "Blue/Red 5 from Lv.6" (§4-24 dual-colour = two single-colour OR lines) + the SDC line.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.6 w/[DM] trait: Cost 5.
        DigivolveReq {
            level: Some(6),
            cost: 5,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
        crate::TypeTrait::VER_2,
    ],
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
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If DNA digivolving, your opponent's Digimon's effects don't affect this Digimon for the turn. Then, delete all of their Digimon with the highest level.",
                "【進化時】ジョグレス進化していたなら、ターン終了まで、このデジモンは相手の効果を受けない。その後、最もLv.の高い相手のデジモン全てを消滅させる。",
                "【進化時】若進行合體進化，在回合結束前，此數碼寶貝不受對方的效果影響。之後，消滅對方全數Lv.最高的數碼寶貝。",
                "【进化时】若进行了合步进化，则直到回合结束为止，此数码宝贝不受到对方的效果影响。此后，消灭对方所有Lv.数值最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] You may play 1 card with [Greymon] in its name or the [Ver.1] trait and 1 card with [Garurumon] in its name or the [Ver.2] trait from this Digimon's digivolution cards without paying the costs. If this effect played, place this Digimon as your top security card.",
                "【アタック終了時】このデジモンの進化元から、名称に「グレイモン」を含むか特徴に「Ver.1」を持つカード1枚と名称に「ガルルモン」を含むか特徴に「Ver.2」を持つカード1枚をコストを支払わずに登場できる。この効果で登場したなら、このデジモンをセキュリティの上に置く。",
                "【攻擊結束時】從此數碼寶貝的進化元中，1張名稱包含「暴龍獸」或擁有「Ver.1」特徵的卡片和1張名稱包含「加魯魯獸」或擁有「Ver.2」特徵的卡片不需耗費消耗值即可登場。若以此效果登場，將此數碼寶貝放置在安全區上面。",
                "【攻击结束时】可以从此数码宝贝的进化源中，不支付费用登场1张名称中包含“暴龙兽”或拥有“Ver.1”特征的卡牌和1张名称中包含“加鲁鲁兽”或拥有“Ver.2”特征的卡牌。若通过此效果登场，则将此数码宝贝置于安防区的最上方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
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

    static OPP_HI: CardDef = CardDef {
        number: "T-HI",
        name: "Himon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_LO: CardDef = CardDef {
        number: "T-LO",
        name: "Lomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The two DNA sources; the blue one also serves as the plain Lv.6 digivolve base.
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "Bluesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static RED6: CardDef = CardDef {
        number: "T-R6",
        name: "Redsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // The [End of Attack] payload: one [Greymon]-name and one [Garurumon]-name digivolution card.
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
    static GARU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &OPP_HI, &OPP_LO, &BLUE6, &RED6, &GREY, &GARU, &SEC_TAMER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 60;
        g.players[0].deck = vec!["T-LO".into(); 4];
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] deletes ALL highest-level opponents; DNA also grants the unaffected immunity.
    #[test]
    fn dna_grants_immunity_and_deletes_highest() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 5; // the DNA line costs 0
        g.players[0].hand = vec!["EX9-021".into()];
        g.players[0].battle.push(inst(1, &["T-B6"])); // blue Lv.6 (left)
        g.players[0].battle.push(inst(2, &["T-R6"])); // red Lv.6 (right)
        g.players[1].battle.push(inst(10, &["T-HI"])); // Lv.6 (highest)
        g.players[1].battle.push(inst(11, &["T-LO"])); // Lv.4
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            &[],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX9-021"))
            .expect("the DNA result is on the field");
        assert!(
            me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::OpponentDigimonEffects))),
            "DNA digivolving grants the unaffected-for-the-turn immunity"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the Lv.6 (highest) opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 is not the highest level"
        );
        assert_eq!(c.memory, 5, "the DNA line costs 0");
    }

    // Non-DNA (Q4764): no immunity, but the highest-level delete still runs.
    #[test]
    fn non_dna_still_deletes_highest() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX9-021".into()];
        g.players[0].battle.push(inst(1, &["T-B6"]));
        g.players[1].battle.push(inst(10, &["T-HI"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-021"));
        assert!(
            !me.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(_))),
            "no DNA → no immunity"
        );
        assert!(c.players[1].battle.is_empty(), "the Lv.6 was deleted");
        assert_eq!(c.memory, 8 - 5, "the blue Lv.6 line costs 5");
    }

    // [End of Attack]: one [Greymon]-name and one [Garurumon]-name digivolution card are played for
    // free, and — because the effect played something — Omnimon Alter-S goes on top of security.
    //
    // Both source slots are resolved from the pre-effect stack; the effect applies higher slots first.
    #[test]
    fn end_of_attack_plays_both_then_self_to_security() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0]
            .battle
            .push(inst(1, &["T-GREY", "T-GARU", "EX9-021"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1,
            ]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack_top().is_some_and(|t| t != "EX9-021")),
            "Alter-S left the battle area"
        );
        let tops: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(
            tops.contains(&"T-GREY") && tops.contains(&"T-GARU"),
            "both digivolution cards were played, got {tops:?}"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("EX9-021"),
            "placed as the TOP security card"
        );
        assert_eq!(c.memory, 8, "both plays were free");
    }

    // No [Greymon]/[Garurumon] digivolution card → the box is skipped entirely: no gate, and
    // Alter-S stays on the field instead of burying itself in security.
    #[test]
    fn end_of_attack_without_candidates_keeps_self_on_field() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-LO", "EX9-021"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-021"),
        );
        assert!(c.players[0].security.is_empty());
    }

    // Q4767: with only ONE of the two categories present, that single card is played on its own —
    // and self still goes to security, because the effect DID play something.
    #[test]
    fn end_of_attack_single_candidate_still_plays_and_buries_self() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-GREY", "EX9-021"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let tops: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert_eq!(tops, ["T-GREY"], "the lone [Greymon] card was played");
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("EX9-021"),
        );
    }
}
