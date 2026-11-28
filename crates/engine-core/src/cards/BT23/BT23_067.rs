//! BT23-067 LadyDevimon（レディーデビモン） — Digimon / Purple / Lv.5 / DP 6000 / play 7 / Ultimate / Virus /
//!   [Fallen Angel]·[CS].
//! Digivolve: Purple/Yellow Lv.4: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait: Cost 3.
//! [Effect]
//!   When this card would be played from the hand, if you have [Angewomon] or [Mirei Mikagura],
//!     reduce the play cost by 3.
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.
//! [Inherited]
//!   ＜Scapegoat＞ (When this Digimon would be deleted other than by your effects, by deleting 1 of
//!     your other Digimon, it isn't deleted.)
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::card_query::catalog::bt23_067 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_067::DELETE_PICK;

/// "you have [Angewomon] or [Mirei Mikagura]" — a battle-area card with either exact name
/// (alias-aware, instance-aware).
fn has_angewomon_or_mirei(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.matches_name(&i.iid(), &query::NAME_EXACT_ANGEWOMON)
            || ctx.matches_name(&i.iid(), &query::NAME_EXACT_2)
    })
}

/// `When::WouldBePlayed`: reduce THIS card's hand-play cost by 3 while an [Angewomon] /
/// [Mirei Mikagura] is in play.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT23-067" || !has_angewomon_or_mirei(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(3)))
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent ≤Lv.4 Digimon (mandatory).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}
pub static CARD: CardDef = CardDef {
    number: "BT23-067",
    name: "レディーデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL, crate::TypeTrait::CS],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played from the hand, if you have [Angewomon] or [Mirei Mikagura], reduce the play cost by 3.",
                "このカードが手札から登場するとき、自分の「エンジェウーモン」/「御神楽ミレイ」がいるなら、支払う登場コスト-3。",
                "這張卡片從手牌中登場時，若場上存在我方的「天女獸」/「御神樂米蕾」，耗費登場消耗值-3。",
                "当此卡牌将要从手牌中登场时，若我方的场上存在“天女兽”/“御神乐美丽”，则需支付的登场费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Scapegoat)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGE: CardDef = CardDef {
        number: "T-ANGE",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn structure_blocker_and_lines() {
        assert!(
            CARD.properties.contains(&Property::Blocker),
            "printed ＜Blocker＞"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "purple/yellow = two single-colour OR lines, never an AND"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3),
            "the yellow Lv.4 OR line exists"
        );
    }

    // With an [Angewomon] in play the hand play costs 7-3=4; the [On Play] deletes the ≤Lv.4 foe.
    #[test]
    fn reduced_play_cost_and_on_play_delete() {
        let reg = Registry::new(vec![&CARD, &ANGE, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-067".into()];
        g.players[0].battle.push(inst(1, &["T-ANGE"]));
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤Lv.4 foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Revert the WouldBePlayed reduction → 7 paid → memory -2 → fail.
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "paid 4 (7 reduced by 3): 5 → 1"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv.4 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 foe survives"
        );
    }

    // [When Digivolving]: the identical ≤Lv.4 delete body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_deletes_le4() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT23-067".into()];
        g.players[0].deck = vec!["T-SRC4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv.4 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 foe survives"
        );
    }

    // Without [Angewomon]/[Mirei Mikagura] the full 7 is paid.
    #[test]
    fn full_cost_without_the_names() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT23-067".into()];
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 1, "paid the full 7: 8 → 1");
    }

    // Inherited ＜Scapegoat＞: the carrier reports the keyword while LadyDevimon is buried.
    #[test]
    fn inherited_grants_scapegoat() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-067", "T-TOP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Scapegoat,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "the carrier gains ＜Scapegoat＞ from the inherited grant"
        );
    }
}
