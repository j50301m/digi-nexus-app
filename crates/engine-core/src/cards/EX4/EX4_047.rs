//! EX4-047 DarkKnightmon（ダークナイトモン） — Black Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Dark Knight]/
//! [Twilight], Virus.
//! Digivolve: Black/Blue Lv.4: Cost 4 (§4-24 dual-colour = two single-colour OR lines).
//! Special Play Condition: DigiXros -2: [SkullKnightmon] × [DeadlyAxemon].
//! Effect: [On Play] Until the end of your opponent's turn, 1 of your Digimon gains ＜Blocker＞. If
//!         DigiXrosing, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!         [On Deletion] Reveal the top 2 cards of your deck. Add 1 card with the [Blue Flare] or
//!         [Twilight] trait among them to your hand. Trash the rest.
//! Inherited: [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, if this Digimon is
//!            [GreyKnightsmon], you may switch the target of attack to this Digimon.
//! Security: (none)
//!
//! - `digixros`: DigiXros -2 [SkullKnightmon] × [DeadlyAxemon] (BT10-066 idiom).
//!
//! - effect[1] `[On Deletion]`: reveal top 2; add 1 [Blue Flare]/[Twilight] card, trash the rest
//!   (BeginReveal → owned Add → Trash remainder).

use crate::card_query::catalog::ex4_047 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_047::BLOCKER_PICK;
use crate::decision::prompt::catalog::ex4_047::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex4_047::SWITCH_GATE;

fn blue_flare_or_twilight(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::TRAIT_EXACT_BLUE_FLARE) || c.matches_trait(&query::TRAIT_EXACT_TWILIGHT)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "1 of your Digimon gains ＜Blocker＞ until the end of your opponent's turn."
    let friendlies = ctx.all_digimons(Filter::your_digimon());
    if let Some(iid) = ctx
        .pick_from_iids_prompt(friendlies, 1, 1, &BLOCKER_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::GrantKeyword {
            targets: vec![iid],
            keyword: Kw::Blocker,
            duration: Duration::UntilNextTurn,
        });
    }
    if ops.is_empty() {
        return dedigivolve_after_blocker(ctx);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        dedigivolve_after_blocker(ctx)
    }))
}

fn dedigivolve_after_blocker(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.event.digixros_material_count().is_some_and(|n| n > 0) {
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        if !opps.is_empty()
            && let Some(iid) = ctx
                .pick_from_iids_prompt(opps, 1, 1, &DEDIGI_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::DeDigivolve { iid, max: 1 });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        2,
        RevealRemainder::Trash,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch.clone());
            let chosen = pick_one_revealed(ctx, &revealed, blue_flare_or_twilight)?;
            let mut ops = Vec::new();
            if let Some(offset) = chosen {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

fn inherited_switch_target(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon is [GreyKnightsmon]" — its EFFECTIVE (top-card) name.
    if !ctx.matches_name(&me, &query::NAME_EXACT_3) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&SWITCH_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-047",
    name: "ダークナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_KNIGHT, crate::TypeTrait::TWILIGHT],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スカルナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["デッドリーアックスモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Until the end of your opponent's turn, 1 of your Digimon gains ＜Blocker＞. If DigiXrosing, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】次の相手のターン終了まで、自分のデジモン1体に≪ブロッカー≫を与える。デジクロスしていたなら、相手のデジモン1体を≪退化1≫。",
                "【登場時】在下一個對方回合結束前，我方1隻數碼寶貝獲得《格擋》。若有進行數碼合體，將對方1隻數碼寶貝《退化1》。",
                "【登场时】直到下个对方的回合结束为止，给与我方的1只数码宝贝《阻挡者》效果。若进行了数码合体，则将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Reveal the top 2 cards of your deck. Add 1 card with the [Blue Flare] or [Twilight] trait among them to your hand. Trash the rest.",
                "【消滅時】自分のデッキの上から2枚オープンする。その中の特徴に「ブルーフレア」か「トワイライト」を持つカード1枚を手札に加える。残りは破棄する。",
                "【消滅時】從我方卡組最上面翻開2張卡片。將其中1張擁有「Blue Flare」或「Twilight」特徵的卡片加入手牌。廢除其餘卡片。",
                "【消灭时】翻开我方卡组最上方的2张卡牌。将其中1张拥有“蓝色闪耀”或“黑军”特征的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, if this Digimon is [GreyKnightsmon], you may switch the target of attack to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、このデジモンが「グレイナイツモン」なら、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，若此數碼寶貝是「暴龍騎士獸」，可將攻擊對象變為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，若此数码宝贝为“灰骑士兽”，则可以将攻击对象变更为此数码宝贝。",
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
                run: |ctx| on_play(ctx),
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
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_switch_target(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SKULL: CardDef = CardDef {
        number: "T-SKULL",
        name: "スカルナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static AXE: CardDef = CardDef {
        number: "T-AXE",
        name: "デッドリーアックスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] via a real DigiXros-2: grant self ＜Blocker＞ AND ＜De-Digivolve 1＞ the opponent's Lv.4.
    // A [Twilight] deck card for the [On Deletion] reveal, a [GreyKnightsmon] body for the inherited
    // redirect, and a Tamer whose [Main] deletes instance 1.
    static TWI: CardDef = CardDef {
        number: "T-TWI",
        name: "Twimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    static GREYKNIGHT: CardDef = CardDef {
        number: "T-GK",
        name: "グレイナイツモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [On Deletion] (effect index 1): reveal the top 2, add the [Twilight] one, trash the rest.
    #[test]
    fn on_deletion_reveals_two_and_adds_twilight() {
        let reg = Registry::new(vec![&CARD, &SKULL, &AXE, &TWI, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX4-047"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].deck = vec!["T-SKULL".into(), "T-TWI".into()]; // tail = deck top
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert!(
            e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Revealed { player: 0, .. }))
        );
        assert!(
            e.game().players[0].hand.is_empty(),
            "public cards are not a temporary hand"
        );
        let mut e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "DarkKnightmon was deleted"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-TWI".to_string()],
            "the [Twilight] card among the revealed 2 was added to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SKULL"),
            "the other revealed card was trashed"
        );
    }

    // Inherited [Opponent's Turn][OPT] (effect index 2): a [GreyKnightsmon] carrier may pull the
    // opponent's attack onto itself.
    #[test]
    fn inherited_greyknightsmon_redirects_the_attack() {
        let reg = Registry::new(vec![&CARD, &SKULL, &AXE, &OPP4, &GREYKNIGHT]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[0].battle.push(inst(5, &["EX4-047", "T-GK"])); // 12000 carrier
        g.players[0].security = vec![SecCard::down("T-SKULL".into())];
        g.players[1].battle.push(inst(9, &["T-O4"])); // 4000 attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)], // "you may switch the target of attack to this Digimon"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the redirected attacker lost the battle against the 12000 carrier"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no security was checked — the attack no longer targeted the player"
        );
    }

    #[test]
    fn on_play_digixros_grants_blocker_and_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &SKULL, &AXE, &OPP_UNDER, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX4-047".into(), "T-SKULL".into(), "T-AXE".into()];
        // Opponent Lv.4 over a Lv.3 (so De-Digivolve strips it).
        g.players[1].battle.push(inst(10, &["T-OU", "T-O4"]));
        let mut e = Engine::new(g, &reg);
        // DigiXros: place SkullKnightmon (hand 1) + DeadlyAxemon (hand 2) under DarkKnightmon (hand 0).
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // The De-Digivolve pick offers the opponent iid 10.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    let host = e.game().players[0].battle.first().unwrap().iid;
                    assert!(crate::has_keyword(e.game(), &reg, host, Property::Blocker));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // The ＜Blocker＞ pick offers only DarkKnightmon (whatever iid it got); take it.
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The opponent Lv.4 was De-Digivolved back to its Lv.3 under-card.
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OU"),
            "opponent De-Digivolved (DigiXros branch)"
        );
    }
}
