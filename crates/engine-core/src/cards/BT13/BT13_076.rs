//! BT13-076 KingEtemon（キングエテモン） — Digimon / Black·Yellow / Lv.6 / DP 12000 / play 13 / digivolve
//!   Black·Yellow Lv.5 cost 5 · [Special Digivolution Condition] 4 from Lv.5 w/[Etemon] or [Sukamon]
//!   in name.
//! Traits: Puppet · Form Mega · Attribute Virus
//! [Effect] [All Turns][Once Per Turn] When another Digimon with [Etemon] or [Sukamon] in its name is
//!   deleted, 1 of your opponent's Digimon gets -3000 DP and gains ＜Security Attack -1＞ until the end
//!   of your opponent's turn.
//!   [Opponent's Turn] All of your Digimon with [Etemon] or [Sukamon] in their names gain ＜Blocker＞
//!   and can't be returned to hands or decks.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2314 the [All Turns] trigger ALSO fires when an OPPONENT's [Etemon]/[Sukamon] Digimon is
//!   deleted — so it is NOT owner-scoped; it reacts to ANY (either side) such deletion.
//!
//! Q&A references: Q2080.

use crate::card_query::catalog::bt13_076 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_076::OPP_PICK;

/// A field Digimon whose name contains [Etemon] or [Sukamon] (alias-aware).
fn etemon_or_sukamon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_name(&query::NAME_CONTAINS_ETEMON)
            || d.matches_name(&query::NAME_CONTAINS_SUKAMON))
}

fn on_another_etemon_sukamon_deleted(ctx: &Ctx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| {
                f.is_digimon
                    && (f.matches_name(&query::NAME_CONTAINS_SUKAMON)
                        || f.matches_name(&query::NAME_CONTAINS_ETEMON))
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &OPP_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: -3000,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::SecurityAttack(-1),
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-076",
    name: "キングエテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] 4 from a Lv.5 w/[Etemon] or [Sukamon] in name.
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name: Some("エテモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name: Some("スカモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns][Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns][Once Per Turn] When another Digimon with [Etemon] or [Sukamon] in its name is deleted, 1 of your opponent's Digimon gets -3000 DP and gains ＜Security Attack -1＞ until the end of your opponent's turn.",
            "【お互いのターン】[ターンに1回]名称に「エテモン」か「スカモン」を含む他のデジモンが消滅したとき、次の相手のターン終了まで、相手のデジモン1体をDP-3000し、≪セキュリティアタック-1≫を与える。",
            "【雙方回合】［每回合1次］其他名稱包含「悟空獸」或「大便獸」的數碼寶貝消滅時，在下一個對方回合結束前，對方1隻數碼寶貝DP值-3000，且造成《安全區攻擊-1》。",
            "【双方的回合】[每回合1次]当名称中包含“猿猴兽”或“大便兽”的其它数码宝贝被消灭时，直到下个对方的回合结束为止，对方1只数码宝贝的DP-3000，并给与其《安防攻击-1》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_another_etemon_sukamon_deleted(ctx),
        },
    )],
    // [Opponent's Turn] your [Etemon]/[Sukamon] Digimon gain ＜Blocker＞ + can't be returned to hand/deck.
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(etemon_or_sukamon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Blocker),
                Modifier::Immune(Immunity::ReturnByEffects),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SUKAMON: CardDef = CardDef {
        number: "T-SUKA",
        name: "スカモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn special_etemon_sukamon_digivolve_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("エテモン") && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("スカモン") && r.cost == 4)
        );
    }

    // [All Turns][OPT]: when another [Sukamon] is deleted, an opponent Digimon gets -3000 + ＜Sec.A-1＞.
    #[test]
    fn another_sukamon_deleted_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &SUKAMON, &OPP, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-076"], false)); // KingEtemon (the reactor)
        g.players[0].battle.push(inst(2, &["T-SUKA"], false)); // another [Sukamon] (deleted, iid 2)
        g.players[0].battle.push(inst(3, &["T-DEL"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // 7000 opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            4000,
            "opponent got -3000 DP (7000 → 4000)"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "opponent gained ＜Security Attack -1＞"
        );
    }

    // [Opponent's Turn]: your [Etemon]/[Sukamon] Digimon gain ＜Blocker＞ + ReturnByEffects immunity.
    #[test]
    fn opp_turn_grants_blocker_and_return_immunity_to_matching() {
        let reg = Registry::new(vec![&CARD, &SUKAMON, &OTHER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-076"], false)); // KingEtemon (self matches [Etemon]? no — name "KingEtemon")
        g.players[0].battle.push(inst(2, &["T-SUKA"], false)); // a [Sukamon]
        g.players[0].battle.push(inst(3, &["T-OTH"], false)); // non-matching
        // KingEtemon's name contains "Etemon" → it matches itself too.
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "self ＜Blocker＞ (name contains Etemon)"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "[Sukamon] ＜Blocker＞"
        );
        let mods2 = crate::collect_modifiers(&g, &reg, 2);
        assert!(
            mods2.contains(&Modifier::Immune(Immunity::ReturnByEffects)),
            "ReturnByEffects immunity"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "non-matching gets nothing"
        );
    }

    // [Opponent's Turn] only: on YOUR turn the grant is off.
    #[test]
    fn grant_off_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &SUKAMON]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-076"], false));
        g.players[0].battle.push(inst(2, &["T-SUKA"], false));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "[Opponent's Turn] only"
        );
    }
}
