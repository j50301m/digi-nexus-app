//! EX4-060 Omnimon Alter-S（オメガモン Alter-S） — digimon / white / Lv.7 / DP 15000 / play 15 / Mega / Virus / [Holy Warrior].
//! Digivolve: colors blue·red; cost 6; level 6.
//! Effect: [特殊進化] 〔ジョグレス〕青Lv.6+赤Lv.6から0 指定のデジモン2体を重ね、アクティブで進化する
//! 【進化時】DP8000以下の相手のデジモン1体を消滅させ、Lv.6以上の相手のデジモン1体をデッキの下に戻す。【お互いのターン】このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元の「ブリッツグレイモン」と「クーレスガルルモン」1枚ずつをコストを支払わずに登場させる。その後、このデジモンを自分のセキュリティの下に裏向きで置く。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_060::PLAY_BLITZ_PICK;
use crate::decision::prompt::catalog::ex4_060::PLAY_CRES_PICK;

use crate::decision::prompt::catalog::ex4_060::DELETE_PICK;
use crate::decision::prompt::catalog::ex4_060::RETURN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let deleted = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?;
    let Some(iid) = deleted else {
        return return_level_six_or_higher(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid }],
        |ctx, _applied| return_level_six_or_higher(ctx),
    ))
}

fn return_level_six_or_higher(ctx: &Ctx) -> RunResult {
    let returned =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().min_level(6), false, &RETURN_PICK)?;
    Ok(match returned {
        Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
        None => Outcome::Nothing,
    })
}

/// `[All Turns]` `When::WouldLeave`: when this Digimon would leave other than by your effect, play up
/// to 1 [BlitzGreymon] + up to 1 [CresGarurumon] from its digivolution cards, then move it to the
/// security-stack bottom face down (the leave is redirected, not aborted-to-trash).
fn would_leave_to_security(ctx: &Ctx) -> RunResult {
    let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "other than by one of YOUR effects".
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon" — self only (`When::WouldLeave` is also swept to board observers).
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    // Q6031/Q6032: each named card present is played, as many as possible; the placement follows
    // whatever the plays did (Q4296: a prohibition stops the play, not the effect; Q3501: the
    // effect runs to its end). The plays are not a "by X" condition, so they are step 1 of a
    // two-step effect and the replacement is the continuation — never a cost the plays could
    // fail. A play op is listed only for a name the digivolution cards hold.
    // One op per name the digivolution cards hold — spelled out rather than iterated, so each
    // name read is a literal the name-helper gate can place against this card's sentence.
    let mut plays: Vec<Op> = Vec::new();
    if name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex4_060::NAME_EXACT_1,
    ) {
        plays.push(Op::PlayUpToNNamedFromDigivolution {
            host: me.clone(),
            name: "ブリッツグレイモン".into(),
            count: 1,
            optional: false,
            pick: PLAY_BLITZ_PICK.clone(),
        });
    }
    if name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex4_060::NAME_EXACT_2,
    ) {
        plays.push(Op::PlayUpToNNamedFromDigivolution {
            host: me.clone(),
            name: "クーレスガルルモン".into(),
            count: 1,
            optional: false,
            pick: PLAY_CRES_PICK.clone(),
        });
    }
    if plays.is_empty() {
        return Ok(to_security_bottom(me));
    }
    Ok(Outcome::then_sequence(plays, move |_ctx, _applied| {
        Ok(to_security_bottom(me))
    }))
}

/// "Then, place this Digimon at the bottom of your security stack face down." — the replacement
/// for the leave, whatever the plays before it did.
fn to_security_bottom(me: Iid) -> Outcome {
    Outcome::move_to_security_replacement(me, false, false)
}

pub static CARD: CardDef = CardDef {
    number: "EX4-060",
    name: "オメガモン Alter-S",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    // Printed cost-area line, official EN "Digivolve Cost 1: BlueRed 6 from Lv.6" — a normal
    // single-source digivolve route, printed SEPARATELY from (and alongside) the
    // `[Special Digivolution Condition] [DNA Digivolution]` line below. Same printed
    // shape as BT1-084's cost-area block, which Q939 rules OR directly — but Q939 names BT1-084,
    // not this card number, so this line's OR reading is grade A− (the shape-generalization step),
    // not A. A colour list in ONE requirement slot is an OR, so two single-colour lines. This line
    // was missing entirely — the card file's own note called it "DNA-only", which
    // the printed cost-area line at the top of the card face contradicts.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with 8000 DP or less, and return 1 of your opponent's level 6 or higher Digimon to the bottom of its owner's deck.",
                "【進化時】DP8000以下の相手のデジモン1体を消滅させ、Lv.6以上の相手のデジモン1体をデッキの下に戻す。",
                "【進化時】消滅對方1隻DP值8000以下的數碼寶貝，並將對方1隻Lv.6以上的數碼寶貝放回卡組下面。",
                "【进化时】消灭对方1只DP不高于8000的数码宝贝，将对方1只Lv.6或更高等级的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by one of your effects, play 1 [BlitzGreymon] and 1 [CresGarurumon] from this Digimon's digivolution cards without paying the costs. Then, place this Digimon at the bottom of your security stack face down.",
                "【お互いのターン】このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元の「ブリッツグレイモン」と「クーレスガルルモン」1枚ずつをコストを支払わずに登場させる。その後、このデジモンを自分のセキュリティの下に裏向きで置く。",
                "【雙方回合】此數碼寶貝因我方效果以外的原因離開對戰區時，此數碼寶貝的進化元「電光暴龍獸」和「偃月加魯魯獸」各1張不需耗費消耗值即可登場。之後，將此數碼寶貝背面朝上放置在安全區下面。",
                "【双方的回合】当此数码宝贝因我方的效果以外的方式将要离开战斗区时，从此数码宝贝的进化源中不支付费用登场1张“电光暴龙兽”和1张“偃月加鲁鲁兽”。此后，将此数码宝贝正面朝下置于我方安防区的最下方。",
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
            When::WouldLeave,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_leave_to_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE6: CardDef = CardDef {
        number: "T-BLUE6",
        name: "Blue6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static RED6: CardDef = CardDef {
        number: "T-RED6",
        name: "Red6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLITZ: CardDef = CardDef {
        number: "T-BLITZ",
        name: "ブリッツグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static CRES: CardDef = CardDef {
        number: "T-CRES",
        name: "クーレスガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "OppSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "OppBig",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OPP_EVADE6: CardDef = CardDef {
        number: "T-OE6",
        name: "Evade6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter of iid 1 by effect (by_player == Some(1) — not our controller).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Lens review: the printed normal (non-DNA) cost-area line was missing entirely
    // before this fix — the card file's own note called it "DNA-only". A mono-colour Lv.6 source
    // now qualifies on its own. Grade A− (not A): same printed shape as BT1-084/Q939, but Q939
    // never names this card number.
    #[test]
    fn normal_digivolve_from_a_mono_colour_lv6_source_now_qualifies() {
        let reg = Registry::new(vec![&CARD, &BLUE6, &RED6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-BLUE6"]));
        g.players[0].battle.push(inst(2, &["T-RED6"]));
        g.players[0].hand = vec!["EX4-060".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "a mono-blue Lv.6 source qualifies via the normal digivolve line"
        );
        assert!(
            sim.can_digivolve(0, 0, 2),
            "a mono-red Lv.6 source qualifies via the normal digivolve line"
        );
    }

    // [DNA Digivolution] blue Lv.6 + red Lv.6 → Omnimon Alter-S, then [When Digivolving] deletes a
    // ≤8000 DP opponent and returns an opponent Lv≥6 to the deck bottom.
    #[test]
    fn dna_digivolve_when_digivolving_delete_and_return() {
        let reg = Registry::new(vec![
            &CARD, &BLUE6, &RED6, &BLITZ, &CRES, &OPP_SMALL, &OPP_BIG, &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BLUE6"])); // blue Lv.6 source
        g.players[0].battle.push(inst(2, &["T-RED6"])); // red Lv.6 source
        g.players[0].hand = vec!["EX4-060".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OS"])); // ≤8000 DP → delete target
        g.players[1].battle.push(inst(11, &["T-OB"])); // Lv.6 → return target
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The delete pick offers iid 10 (≤8000); the return pick offers iid 11 (Lv≥6).
                    let pick = if options.contains(&10) { 10 } else { 11 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤8000 DP opponent deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.6 opponent returned to deck"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OB"),
            "…to the deck bottom"
        );
    }

    #[test]
    fn evaded_level_six_delete_target_is_still_returned() {
        let reg = Registry::new(vec![&CARD, &BLUE6, &RED6, &OPP_EVADE6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BLUE6"]));
        g.players[0].battle.push(inst(2, &["T-RED6"]));
        g.players[0].hand = vec!["EX4-060".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OE6"]));
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        let mut saw_return_pool = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(&RETURN_PICK) =>
                {
                    assert!(
                        options.contains(&10),
                        "the evaded Lv.6 is offered by the post-delete return pick"
                    );
                    saw_return_pool = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_return_pool,
            "the return step paused after the evaded delete"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the evaded Lv.6 remained a legal return target"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OE6"),
            "the surviving delete target was returned to deck bottom"
        );
    }

    // [All Turns] would-leave: an opponent effect deletion redirects Omnimon Alter-S to the security
    // bottom face down, first playing [BlitzGreymon] + [CresGarurumon] from its digivolution cards.
    #[test]
    fn would_leave_plays_pair_then_moves_to_security() {
        let reg = Registry::new(vec![&CARD, &BLITZ, &CRES, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn: p1 deletes p0's Omnimon by effect
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        // Omnimon Alter-S over [BlitzGreymon] + [CresGarurumon] digivolution cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-BLITZ", "T-CRES", "EX4-060"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Omnimon Alter-S left the battle area"
        );
        // The pair was played from the digivolution cards.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BLITZ".to_string()]),
            "[BlitzGreymon] played from digivolution cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-CRES".to_string()]),
            "[CresGarurumon] played from digivolution cards"
        );
        // Omnimon Alter-S landed at the security BOTTOM face down (index 0, the fixed filler at top).
        assert_eq!(c.players[0].security.len(), 2);
        assert_eq!(
            c.players[0]
                .security
                .first()
                .map(|s| (s.card.as_str(), s.faceup)),
            Some(("EX4-060", false)),
            "…at the security stack bottom, face down"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX4-060"),
            "not trashed (redirected)"
        );
    }

    /// p1 deletes p0's Omnimon Alter-S (iid 1, stacked over `under`) by effect; drive to idle.
    fn delete_by_opponent_effect<'r>(reg: &'r Registry, under: &[&str]) -> Engine<'r> {
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        let mut stack: Vec<&str> = under.to_vec();
        stack.push("EX4-060");
        g.players[0].battle.push(inst(1, &stack));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e
    }

    fn prevent_logged(e: &Engine<'_>) -> bool {
        e.events().iter().any(|ev| {
            matches!(
                ev,
                ClientEvent::EffectActivated {
                    source,
                    owner: 0,
                    timing: Some(EffectTiming::Prevent),
                    ..
                } if source.card.as_deref() == Some("EX4-060")
            )
        })
    }

    fn at_security_bottom_face_down(c: &Game) -> bool {
        c.players[0].security.len() == 2
            && c.players[0]
                .security
                .first()
                .is_some_and(|s| s.card == "EX4-060" && !s.faceup)
    }

    // Q6032: only [BlitzGreymon] among the digivolution cards — it is played, and the security
    // placement still happens as an accepted prevent (no play op is issued for the absent name).
    #[test]
    fn would_leave_with_only_blitzgreymon_plays_it_and_still_reaches_security() {
        let reg = Registry::new(vec![&CARD, &BLITZ, &CRES, &DELETER, &FILLER]);
        let e = delete_by_opponent_effect(&reg, &["T-BLITZ"]);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BLITZ".to_string()]),
            "[BlitzGreymon] played from the digivolution cards"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Omnimon Alter-S left the battle area"
        );
        assert!(
            at_security_bottom_face_down(c),
            "…to the security stack bottom, face down: {:?}",
            c.players[0].security
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX4-060"),
            "not trashed (redirected)"
        );
        assert!(
            prevent_logged(&e),
            "the replacement is recorded as an accepted prevent; got {:?}",
            e.events()
        );
    }

    // Q4296 / Q3501: [BlitzGreymon] is present but a "can't play Digimon by effects" prohibition
    // on this card's owner stops the play — the card stays under, the effect runs to its end,
    // and Omnimon Alter-S still reaches the security bottom as an accepted replacement (it is
    // not deleted for a "cost" it never had).
    #[test]
    fn would_leave_under_a_play_prohibition_skips_the_play_and_still_reaches_security() {
        let reg = Registry::new(vec![&CARD, &BLITZ, &CRES, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BLITZ", "EX4-060"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        // The BT8-097 shape: p0 can't play Digimon by effects this turn.
        g.cant_play_digimon_by_effect = Some(0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BLITZ".to_string()]),
            "[BlitzGreymon] was not played — the prohibition stopped the play"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BLITZ"),
            "…so it left with the stack teardown: {:?}",
            c.players[0].trash
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Omnimon Alter-S left the battle area"
        );
        assert!(
            at_security_bottom_face_down(c),
            "…to the security stack bottom, face down: {:?}",
            c.players[0].security
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX4-060"),
            "not trashed (redirected)"
        );
        assert!(
            prevent_logged(&e),
            "the replacement is recorded as an accepted prevent; got {:?}",
            e.events()
        );
    }

    // Neither named card among the digivolution cards: nothing is played, the security placement
    // is still the accepted replacement.
    #[test]
    fn would_leave_with_neither_named_card_still_reaches_security() {
        let reg = Registry::new(vec![&CARD, &BLITZ, &CRES, &DELETER, &FILLER]);
        let e = delete_by_opponent_effect(&reg, &["T-FILL"]);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Omnimon Alter-S left the battle area"
        );
        assert!(
            c.players[0].battle.is_empty(),
            "nothing was played: {:?}",
            c.players[0]
                .battle
                .iter()
                .map(|i| i.stack())
                .collect::<Vec<_>>()
        );
        assert!(
            at_security_bottom_face_down(c),
            "…to the security stack bottom, face down: {:?}",
            c.players[0].security
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the other digivolution card is trashed with the stack teardown"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX4-060"),
            "not trashed (redirected)"
        );
        assert!(
            prevent_logged(&e),
            "the replacement is recorded as an accepted prevent; got {:?}",
            e.events()
        );
    }

    // A SECOND [BlitzGreymon] printing — so a test can tell which one was played.
    static BLITZ2: CardDef = CardDef {
        number: "T-BLITZ2",
        name: "ブリッツグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [BlitzGreymon] digivolution cards, WHICH one "up to 1" plays is
    // the player's choice. Slot 0 is a non-qualifying filler, so the second candidate is the THIRD
    // slot — an answer read as a slot index plays the wrong card.
    #[test]
    fn the_player_chooses_which_blitzgreymon_is_played() {
        let reg = Registry::new(vec![&CARD, &BLITZ, &BLITZ2, &CRES, &DELETER, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(
            1,
            &["T-FILL", "T-BLITZ", "T-BLITZ2", "T-CRES", "EX4-060"],
        ));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut first_label: Option<PromptText> = None;
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    if candidates.is_empty() {
                        candidates = options.clone();
                        first_label = label;
                    }
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND [BlitzGreymon]
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["T-BLITZ".to_string(), "T-BLITZ2".to_string()],
            "both [BlitzGreymon] digivolution cards were offered"
        );
        assert_eq!(
            first_label,
            Some(PLAY_BLITZ_PICK.text().clone()),
            "the window names the card it is asking about, not just the action"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BLITZ2".to_string()]),
            "the [BlitzGreymon] the player chose is the one that was played"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BLITZ".to_string()]),
            "the candidate the player did NOT choose was not played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-CRES".to_string()]),
            "the other name's only card was played without a question"
        );
    }
}
