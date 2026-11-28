//! BT21-021 OmniShoutmon（オメガシャウトモン） — Digimon / Red·Yellow / Lv.5 / DP 8000 / play 8 / Ultimate / Data /
//!   [Dragonkin]·[Xros Heart]·[Hero].
//! Digivolve: Red/Yellow Lv.4: Cost 4 (two single-colour OR lines, §4-24). PLUS [Special Digivolution
//!   Condition] [Digivolve] [Shoutmon]: Cost 4 / Lv.4 w/[Xros Heart]/[Hero] trait: Cost 3.
//! [Effect]
//!   This card is also treated as [Shoutmon] for DigiXros.
//!   [End of Attack] You may play 1 card with the [Xros Heart], [Blue Flare] or [Hero] trait from your
//!     hand with the play cost reduced by 5. If you did, delete this Digimon.
//!   [On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your
//!     hand or trash under any of your Tamers. Then, ＜Save＞.
//! [Inherited] [Your Turn] This Digimon with the [Xros Heart] trait gains ＜Rush＞.
//! [Security] (none)
//! [Special Play Condition] DigiXros -2: [Shoutmon]
//! Q&A: Q4529 — you CANNOT use the [End of Attack] effect to delete this card without playing a card.
//!   Q4530 — you may play a Tamer with this effect and then place this card under it (the deletion
//!   resolves into the [On Deletion] ＜Save＞ family).
//!
//! Q&A references: Q3068, Q3089.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_021::PLACE_PICK;
use crate::decision::prompt::catalog::bt21_021::PLACE_TAMER;
use crate::decision::prompt::catalog::bt21_021::PLAY_GATE;
use crate::decision::prompt::catalog::bt21_021::PLAY_PICK;

/// A PLAYABLE hand card (Digimon/Tamer) with the [Xros Heart], [Blue Flare] or [Hero] trait.
fn playable_xh_bf_hero(d: LiveCard<'_>) -> bool {
    matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
        && (crate::card_query::catalog::bt21_021::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_021::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt21_021::TRAIT_EXACT_3.matches(&d))
}

/// "a Digimon card with the [Xros Heart] or [Blue Flare] trait".
fn xros_heart_or_blue_flare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_021::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_021::TRAIT_EXACT_2.matches(&d))
}

/// `[End of Attack]`: you may play 1 [Xros Heart]/[Blue Flare]/[Hero] card from hand (−5 cost); if you
/// did, delete this Digimon (Q4529: no play ⇒ no delete).
fn delete_after_play(_ctx: &Ctx, me: Iid, applied: &Applied) -> RunResult {
    if applied.played().is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Delete { iid: me }]))
}

fn end_of_attack(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(playable_xh_bf_hero))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                payment: Payment::PrintedCost { discount: 5 },
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            move |ctx, applied| delete_after_play(ctx, me, applied),
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[On Deletion]`: optionally place a matching Digimon, then resolve ＜Save＞ from the current state.
fn save_after_place(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        save_on_deletion_step(ctx)?.into_iter().collect(),
    ))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_heart_or_blue_flare) {
            cands.push((Zone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_heart_or_blue_flare) {
            cands.push((Zone::Trash, i, c.clone()));
        }
    }
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    let place = if !cands.is_empty() && !tamers.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = if cands.windows(2).all(|w| w[0].0 == w[1].0) {
            Vec::new()
        } else {
            cands
                .iter()
                .map(|(z, _, _)| match z {
                    Zone::Trash => CardZone::Trash,
                    _ => CardZone::Hand,
                })
                .collect()
        };
        let Some(&j) = ctx
            .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
            .first()
        else {
            return save_after_place(ctx);
        };
        let Some((zone, index, _)) = cands.get(j).cloned() else {
            return save_after_place(ctx);
        };
        let tamer = match tamers.as_slice() {
            [only] => only.clone(),
            _ => match ctx
                .pick_from_iids_prompt(tamers, 1, 1, &PLACE_TAMER)?
                .into_iter()
                .next()
            {
                Some(tamer) => tamer,
                None => return save_after_place(ctx),
            },
        };
        Some(match zone {
            Zone::Trash => Op::PlaceTrashCardUnderTamer {
                player: p,
                trash_index: index,
                tamer,
            },
            _ => Op::PlaceUnderTamerFromHand {
                tamer,
                hand_indices: vec![index],
            },
        })
    } else {
        None
    };
    match place {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            save_after_place(ctx)
        })),
        None => save_after_place(ctx),
    }
}

/// inherited `[Your Turn]` ＜Rush＞ while the carrier has the [Xros Heart] trait.
fn rush_while_xros_heart_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt21_021::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-021",
    name: "オメガシャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("シャウトモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::HERO,
    ],
    // "also treated as [Shoutmon] FOR DIGIXROS" (Q3068 on the same-named BT19-012) — scoped, so it
    // is read by the material slot below and by nothing else.
    xros_also_named: &["シャウトモン"],
    // [Special Play Condition] DigiXros -2: [Shoutmon].
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            name: crate::NameRequirement::Exact(&["シャウトモン"]),
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under any of your Tamers. Then, ＜Save＞.",
                "【消滅時】自分の手札/トラッシュから、特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置ける。その後、≪セーブ≫。",
                "【消滅時】從我方手牌/廢卡區中，可將1張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面。之後，《儲存》。",
                "【消灭时】可以从我方的手牌/废弃区中，将1张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师的下方。此后，《保存》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] You may play 1 card with the [Xros Heart], [Blue Flare] or [Hero] trait from your hand with the play cost reduced by 5. If you did, delete this Digimon.",
                "【アタック終了時】自分の手札から、特徴に「クロスハート」/「ブルーフレア」/「ヒーロー」を持つカード1枚を支払う登場コスト-5で登場できる。そうしたなら、このデジモンを消滅させる。",
                "【攻擊結束時】從我方手牌中，1張擁有「Xros Heart」/「Blue Flare」/「英雄」特徵的卡片耗費登場消耗值-5即可登場。若有進行此動作，消滅此數碼寶貝。",
                "【攻击结束时】可以从我方的手牌中，以需支付的登场费用-5登场1张拥有“Xros Heart”/“蓝色闪耀”/“HERO”特征的卡牌。若那样做的话，则消灭此数码宝贝。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: rush_while_xros_heart_condition,
            grants: &[Modifier::Keyword(Property::Rush)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH_DIGI: CardDef = CardDef {
        number: "T-XH",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// The alias is scoped to DigiXros (Q3068 on the identically-worded BT19-012). The
    /// discriminating half is the NEGATIVE one: unconditional, the alias answered this card's own
    /// `[Digivolve] [Shoutmon]: Cost 4` line, so a second copy in hand became a legal digivolution
    /// source for the copy on the field — no other printed line accepts a Lv.5 source.
    #[test]
    fn shoutmon_alias_applies_only_to_digixros() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT21-021"]));
        g.players[0].hand = vec!["BT21-021".into()];
        g.players[0].deck = vec!["BT21-021".into(), "BT21-021".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "outside DigiXros this card is not a [Shoutmon], so a second copy cannot ride its own \
             `[Digivolve] [Shoutmon]: Cost 4` line onto the first (Q3068)"
        );
        assert!(
            legal.contains(&Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new(),
            }),
            "its own DigiXros -2: [Shoutmon] slot still accepts the field copy"
        );
        // NON-DISCRIMINATING, stated so it is not mistaken for evidence: a material slot reads the
        // name with CONTAINS and the printed "OmniShoutmon" already contains "Shoutmon", so the
        // DigiXros half holds with or without the alias (the BT11-015 caveat).
        assert!(
            !crate::test_name_is(&CARD, "シャウトモン"),
            "the alias must not answer an exact-name read outside DigiXros"
        );
        assert!(
            crate::test_name_is(&CARD, "オメガシャウトモン"),
            "printed name"
        );
    }

    // [End of Attack]: play a [Xros Heart] Digimon (−5), then self-delete; the [On Deletion] then ＜Save＞s.
    #[test]
    fn end_of_attack_plays_minus5_then_deletes_self() {
        let reg = Registry::new(vec![&CARD, &XH_DIGI, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        let mut omni = inst(1, &["BT21-021"]);
        omni.entered_turn = 1; // not summoning-sick → can attack
        g.players[0].battle.push(omni);
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[0].hand = vec!["T-XH".into()];
        g.players[1].security = vec!["T-XH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The [Xros Heart] Digimon was played (cost 6 − 5 = 1), then OmniShoutmon self-deleted.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-XH")),
            "[Xros Heart] played"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "OmniShoutmon self-deleted (Q4529 — a card was played)"
        );
    }

    #[test]
    fn inherited_keyword_changes_battle_outcome() {
        static HOST: CardDef = CardDef {
            number: "TEST-KW-HOST",
            card_type: CardType::Digimon,
            dp: CardNumber::new(6000),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(Instance::new(
            1,
            vec![CARD.number.into(), HOST.number.into()],
        ));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Rush, true);
        g.players[0].battle[0] = Instance::new(1, vec![HOST.number.into()]);
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Rush, false);
    }
}
