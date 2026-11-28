//! BT6-016 Jesmon（ジエスモン） — Red Digimon, Lv.6, DP 11000, play cost 11, Mega, [Holy Warrior]/[Royal
//! Knight], Data.
//! Digivolve: Red Lv.5: Cost 3.
//! Effect: [When Attacking] You may play 1 Digimon card with [Sistermon] in its name from your hand
//!         or trash without paying its memory cost.
//!         [Your Turn][Once Per Turn] When you play another Digimon, this Digimon gets +3000 DP and
//!         ＜Piercing＞ for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1409.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_016::PLAY_SISTERMON;

fn when_attacking_play_sistermon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |argument_0| {
            sistermon_digimon(
                &argument_0,
                &crate::card_query::catalog::bt6_016::NAME_CONTAINS_1,
            )
        },
        &PLAY_SISTERMON,
    )
}

fn on_play_another_digimon(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller || *iid == me {
            return false; // "when YOU play ANOTHER Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: me.clone(),
            delta: 3000,
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-016",
    name: "ジエスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying its memory cost.",
                "【アタック時】自分の手札かトラッシュから、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】從我方的手牌或廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方的手牌或废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play another Digimon, this Digimon gets +3000 DP and ＜Piercing＞ for the turn. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)",
                "【自分のターン】［ターンに1回］他の自分のデジモンが登場したとき、このターンの間、このデジモンのDPを+3000し、≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンだけを消滅させたとき、このデジモンはセキュリティをチェックする）を得る。",
                "【我方回合】［每回合1次］我方其他的數碼寶貝登場時，在這個回合，此數碼寶貝的DP值+3000，並獲得《貫通》（此數碼寶貝進行攻擊的對戰階段只消滅對方數碼寶貝時，此數碼寶貝將進行確認安全區）。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场时，本回合中，此数码宝贝的DP+3000，并获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，此数码宝贝将判定安防卡牌）效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_play_sistermon(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_play_another_digimon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SISTER: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn dp_buff(inst: &Instance) -> i32 {
        inst.buffs()
            .iter()
            .filter_map(|b| match b.kind {
                BuffKind::Dp(d) => Some(d),
                _ => None,
            })
            .sum()
    }
    fn has_kw_buff(inst: &Instance, kw: Kw) -> bool {
        inst.buffs().iter().any(|b| b.kind == BuffKind::Keyword(kw))
    }

    #[test]
    fn buffs_self_when_you_play_another_digimon() {
        let reg = Registry::new(vec![&CARD, &SISTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Deep on p0's side so paying the 5-cost Sistermon never flips the turn (keeps the
        // [Your Turn] gate satisfied when the broadcast resolves).
        g.memory = 20;
        g.next_iid = 10; // bump past the pre-placed Jesmon (iid 1) so the played Digimon gets a fresh iid
        g.players[0].battle.push(stack_of(1, &["BT6-016"]));
        g.players[0].hand = vec!["T-SIS".into()];
        let mut e = Engine::new(g, &reg);
        // Hard-play the Sistermon ⇒ Jesmon's [Your Turn] WhenPlayed fires.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let jes = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Jesmon present");
        assert_eq!(dp_buff(jes), 3000, "+3000 DP this turn");
        assert!(
            has_kw_buff(jes, Kw::Piercing),
            "gained ＜Piercing＞ this turn"
        );
    }

    // effect[0] [When Attacking]: you may play 1 [Sistermon]-named Digimon from hand/trash free.
    #[test]
    fn when_attacking_plays_sistermon_from_hand() {
        let reg = Registry::new(vec![&CARD, &SISTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["BT6-016"]));
        g.players[0].hand = vec!["T-SIS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIS")),
            "the [Sistermon] Digimon was played for free via [When Attacking]"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-SIS"));
    }

    #[test]
    fn no_self_buff_from_jesmons_own_play() {
        // Playing Jesmon itself is not "ANOTHER Digimon" — but Jesmon is hard-played here, and its
        // own [Your Turn] box reads the play of OTHERS. A fresh Jesmon getting played should NOT
        // buff itself.
        let reg = Registry::new(vec![&CARD, &SISTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 11;
        g.players[0].hand = vec!["BT6-016".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let jes = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT6-016"))
            .expect("Jesmon present");
        assert_eq!(dp_buff(jes), 0, "no self-buff from its own play");
    }
}
