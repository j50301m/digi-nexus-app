//! EX7-006 Yaamon（ヤーモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser][LIBERATOR].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [When Attacking] [Once Per Turn] If you have 4 or fewer cards in your hand, this
//!            Digimon may digivolve into a Digimon card with the [Dark Dragon] or [Evil Dragon]
//!            trait in the trash.
//! Security: (none)
//!
//! References: §8-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_006::TRASH_DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex7_006::TRASH_DIGIVOLVE_PICK;

/// A trash [Dark Dragon] or [Evil Dragon] trait Digimon card.
fn dark_or_evil_dragon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex7_006::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex7_006::TRAIT_EXACT_2.matches(&d))
}

/// `[When Attacking][Once Per Turn]`: if you have ≤4 cards in hand, this Digimon may digivolve into
/// a trash [Dark Dragon]/[Evil Dragon] Digimon card (requirement-respecting, no cost modifier).
fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let me = match ctx.self_iid.clone() {
        Some(iid) => iid,
        None => return Ok(Outcome::Nothing),
    };
    // "If you have 4 or fewer cards in your hand" — the controller's hand.
    let hand_len = ctx.game.hand_len(ctx.controller);
    if hand_len > 4 {
        return Ok(Outcome::Nothing);
    }
    // Trash [Dark Dragon]/[Evil Dragon] Digimon cards this Digimon can reach — an unmet
    // requirement is not a candidate.
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Trash,
            &crate::effect_evolution::catalog::ex7_006::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &dark_or_evil_dragon,
        )
        .into_iter()
        .filter_map(|i| {
            ctx.game
                .trash(ctx.controller)
                .get(i)
                .map(|c| (i, c.clone()))
        })
        .collect();
    // "you may" → labeled yes/no gate first; empty candidates ⇒ the whole box is skipped.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&TRASH_DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &TRASH_DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((trash_index, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: me,
            trash_index,
            payment: Payment::PrintedCost { discount: 0 }, // no printed cost modifier,
            requirements: crate::effect_evolution::catalog::ex7_006::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-006",
    name: "ヤーモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If you have 4 or fewer cards in your hand, this Digimon may digivolve into a Digimon card with the [Dark Dragon] or [Evil Dragon] trait in the trash.",
            "【アタック時】[ターンに1回]自分の手札が4枚以下なら、このデジモンをトラッシュの特徴に「魔竜型」/「邪竜型」を持つデジモンカードに進化できる。",
            "【攻擊時】［每回合1次］若我方手牌在4張卡片以下，此數碼寶貝可以進化成廢卡區中擁有「魔龍型」/「邪龍型」特徵的數碼寶貝卡。",
            "【攻击时】[每回合1次]若我方持有的手牌不多于4张，则可以将此数码宝贝进化成废弃区中的拥有“魔龙型”/“邪龙型”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.3 host top (Yaamon buried) — the attacker; accepts the trash target's line.
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Dark Dragon] Lv.4 trash target; its printed line accepts a purple Lv.3 host for cost 3.
    static DD4: CardDef = CardDef {
        number: "T-DD4",
        name: "DarkDragon4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-dragon Lv.4 trash card (control: never a candidate).
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A filler for hand/deck.
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ≤4 hand + a valid [Dark Dragon] trash target → offer to digivolve the host into it (cost 3,
    // requirements respected). Drive the real attack flow.
    #[test]
    fn digivolves_host_into_trash_dark_dragon() {
        let reg = Registry::new(vec![&CARD, &HOST3, &DD4, &PLAIN4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        // Host: Host3mon (purple Lv.3) with Yaamon as its digivolution card.
        g.players[0].battle.push(inst(1, &["EX7-006", "T-HOST3"]));
        g.players[0].hand = vec!["T-FILL".into()]; // 1 card ≤ 4
        g.players[0].trash = vec!["T-PL4".into(), "T-DD4".into()]; // the DD4 is the valid target
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-DD4"),
            "the host digivolved into the trash [Dark Dragon] card"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-DD4"),
            "the target left the trash"
        );
    }

    // REVERT-PROOF hand gate: with 5 cards in hand, the box does not fire (no yes/no offered).
    #[test]
    fn not_offered_with_five_cards_in_hand() {
        let reg = Registry::new(vec![&CARD, &HOST3, &DD4, &FILLER]);
        let answers = [Answer::Bool(true)]; // if the gate ever fires, this would accept it
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-006", "T-HOST3"]));
        g.players[0].hand = vec!["T-FILL".into(); 5]; // 5 cards > 4
        g.players[0].trash = vec!["T-DD4".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-006".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                when_attacking(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "with 5 cards in hand the box does not fire"
        );
    }

    // No [Dark Dragon]/[Evil Dragon] card in trash → the gate is not even offered (empty candidates).
    #[test]
    fn not_offered_without_valid_trash_target() {
        let reg = Registry::new(vec![&CARD, &HOST3, &PLAIN4, &FILLER]);
        let answers = [Answer::Bool(true)];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-006", "T-HOST3"]));
        g.players[0].hand = vec!["T-FILL".into()]; // ≤4
        g.players[0].trash = vec!["T-PL4".into()]; // only a non-dragon card
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX7-006".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                when_attacking(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no [Dark Dragon]/[Evil Dragon] trash target → the gate is not offered"
        );
    }
}
