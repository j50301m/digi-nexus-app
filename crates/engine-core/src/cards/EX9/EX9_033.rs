//! EX9-033 Kaguyamon（カグヤモン） — Yellow/Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, Puppet/LIBERATOR,
//!   Data.  (play cost 12 per the official card-QA oracle; the local dump's `3` is stale — a Lv.6
//!   Mega DP 12000 is cost 12, matching sibling Hydramon EX9-044 Lv.6 cost 11.)
//! Digivolve: Yellow/Purple Lv.5: Cost 4.
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Puppet] trait: Cost 3.
//! Effect: [All Turns] All of your Tokens and [Puppet] trait Digimon gain ＜Alliance＞ and ＜Blocker＞.
//!         [All Turns] [Once Per Turn] When other Digimon are deleted, delete 1 of your opponent's
//!         lowest level Digimon.
//!         [End of Your Turn] [Once Per Turn] You may play 1 level 4 or lower [Puppet] trait Digimon
//!         card from your trash without paying the cost.
//! Inherited: (none — a Lv.6 Mega prints no inherited box)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_033::LOWEST_PICK;
use crate::decision::prompt::catalog::ex9_033::PLAY_GATE;

/// The board-grant recipients: a controller's Token (§4-21) OR a [Puppet]-trait Digimon.
fn token_or_puppet(d: &FieldCard<'_>) -> bool {
    d.is_token()
        || (d.is_digimon() && crate::card_query::catalog::ex9_033::TRAIT_EXACT_1.matches(&d))
}

/// The `delete_one_lowest_opponent` level metric: the target's EFFECTIVE level, existence
/// preserved. Ruling 57 invariant A (§2-9-2 "no Lv. / Lv.- IS no level" + **Q2807** + **Q3796**):
/// a LEVEL-LESS Digimon has no level, so it neither sets nor ties the level extreme, and with no
/// levelled Digimon on the board there is no lowest level at all. The previous `i32::MAX` sentinel
/// was right only while a levelled rival existed — with none, every candidate tied at the sentinel
/// and ALL of them read as "lowest".
fn level_metric(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    ctx.level(&iid)
}

/// `[All Turns][Once Per Turn]` `When::OnAnyDeletion`: when OTHER Digimon are deleted, delete 1 of
/// the opponent's lowest-level Digimon.
fn on_other_deleted(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    delete_one_lowest_opponent(ctx, level_metric, &LOWEST_PICK)
}

/// "level 4 or lower [Puppet] trait Digimon card" (the trash-play candidate predicate).
fn level4_or_lower_puppet(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex9_033::TRAIT_EXACT_1.matches(&d)
}

/// `[End of Your Turn][Once Per Turn]`: you may play 1 level-≤4 [Puppet] Digimon from your trash free.
fn end_of_turn_play_puppet(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], level4_or_lower_puppet, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX9-033",
    name: "カグヤモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Yellow/Purple Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[Puppet] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] You may play 1 level 4 or lower [Puppet] trait Digimon card from your trash without paying the cost.",
                "【自分のターン終了時】[ターンに1回]自分のトラッシュから、特徴に「パペット型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方回合結束時】［每回合1次］從我方廢卡區中，1張擁有「玩偶型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的回合结束时】[每回合1次]可以从我方的废弃区中，不支付费用登场1张拥有“玩偶型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When other Digimon are deleted, delete 1 of your opponent's lowest level Digimon.",
                "【お互いのターン】[ターンに1回]他のデジモンが消滅したとき、最もLv.の低い相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，消滅對方1隻Lv.最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当其它的数码宝贝被消灭时，消灭对方1只Lv.数值最低的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_deleted(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_play_puppet(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(token_or_puppet),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Blocker),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Puppet] Lv.3 Digimon — a board-grant recipient AND a trash-play candidate.
    static PUPPET3: CardDef = CardDef {
        number: "T-PUP3",
        name: "Puppet3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A non-Puppet Digimon (not a grant recipient).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Opponent Digimon at different levels (for the lowest-level pick).
    static OPP_L3: CardDef = CardDef {
        number: "T-O3",
        name: "OppLo",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L5: CardDef = CardDef {
        number: "T-O5",
        name: "OppHi",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns] board grant: a controller's [Puppet] Digimon gains ＜Alliance＞ + ＜Blocker＞; a
    // non-Puppet does not.
    #[test]
    fn board_grants_alliance_and_blocker_to_puppet() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX9-033"])); // the source
        g.players[0].battle.push(inst(2, &["T-PUP3"])); // a [Puppet] recipient
        g.players[0].battle.push(inst(3, &["T-PLAIN"])); // NOT a recipient
        assert!(crate::has_keyword(&g, &reg, 2, Property::Alliance));
        assert!(crate::has_keyword(&g, &reg, 2, Property::Blocker));
        assert!(!crate::has_keyword(&g, &reg, 3, Property::Alliance));
        assert!(!crate::has_keyword(&g, &reg, 3, Property::Blocker));
        // Self ([Puppet]) also gains them.
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &PUPPET3, &PLAIN, &OPP_L3, &OPP_L5])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g
    }

    // [All Turns][OPT]: p0's own attacker (4000) dies to the suspended 7000 blocker-less defender;
    // that OTHER Digimon's deletion makes Kaguyamon delete the opponent's LOWEST-level Digimon —
    // the bystander level-3, which never took part in the battle.
    #[test]
    fn other_deletion_deletes_lowest_level_opponent() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-033"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"])); // 4000, the doomed attacker
        let mut hi = inst(11, &["T-O5"]); // 7000
        hi.suspended = true; // §11-2: only a suspended Digimon can be attacked
        g.players[1].battle.push(hi);
        g.players[1].battle.push(inst(10, &["T-O3"])); // level 3 bystander = the lowest
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(11),
            },
            &[], // one unique lowest → no tie pick
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-3 bystander was deleted by the [All Turns] box"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-5 battler survived — it is not the lowest"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "p0's attacker lost the battle (the deletion that triggered this)"
        );
    }

    // [All Turns][Once Per Turn]: a SECOND deletion in the same turn adds no further deletion.
    #[test]
    fn once_per_turn_caps_the_extra_deletion() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-033"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN"]));
        g.players[0].battle.push(inst(3, &["T-PLAIN"]));
        let mut hi = inst(11, &["T-O5"]);
        hi.suspended = true;
        g.players[1].battle.push(hi);
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(12, &["T-O3"]));
        let mut e = Engine::new(g, &reg);
        // First attacker dies → one of the two tied level-3s is picked and deleted.
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(11),
            },
            &[Answer::Iids(vec![10])], // two level-3s tie → labeled pick
        );
        assert_eq!(e.committed().players[1].battle.len(), 2);
        // Second attacker dies the same turn → the box is spent, so nobody else goes.
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 3,
                target: crate::AttackTargetData::Digimon(11),
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1].battle.len(),
            2,
            "the once-per-turn box did not fire a second time"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 12));
    }

    // [End of Your Turn][OPT]: passing ends p0's turn and plays a level-≤4 [Puppet] from the trash
    // for free (no memory paid).
    #[test]
    fn end_of_turn_plays_puppet_from_trash() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-033"]));
        g.players[0].trash = vec!["T-PLAIN".into(), "T-PUP3".into()];
        g.players[1].deck = vec!["T-O3".into()]; // the handover chains p1's draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP3")),
            "the [Puppet] came back from the trash"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN".to_string()],
            "the non-[Puppet] was never a candidate"
        );
    }

    // Declining the "you may" gate leaves the trash untouched.
    #[test]
    fn end_of_turn_decline_plays_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-033"]));
        g.players[0].trash = vec!["T-PUP3".into()];
        g.players[1].deck = vec!["T-O3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[Answer::Bool(false)]);
        assert_eq!(
            e.committed().players[0].trash,
            vec!["T-PUP3".to_string()],
            "still in the trash"
        );
    }

    // [End of Your Turn]: it is the OPPONENT's turn that ends here, so the box stays silent —
    // an unscripted gate would fail this test.
    #[test]
    fn end_of_turn_not_on_opponent_turn() {
        let reg = registry();
        let mut g = base_game();
        g.turn = 1; // p1 holds the turn; p1 passing ends THEIR turn
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["EX9-033"]));
        g.players[0].trash = vec!["T-PUP3".into()];
        g.players[0].deck = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.committed().players[0].trash, vec!["T-PUP3".to_string()]);
    }
}
