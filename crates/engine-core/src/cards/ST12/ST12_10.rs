//! ST12-10 Jesmon（ジエスモン） — Red Digimon, Lv.6, DP 12000, play cost 12, Mega, [Holy Warrior]/[Royal
//! Knight], Data.
//! Digivolve: 4 from a Lv.5 Red.
//! Effect: [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more
//!         memory.)
//!         [When Attacking] You may play 1 Digimon card with [Sistermon] in its name from your
//!         hand without paying its memory cost.
//!         [Your Turn][Once Per Turn] When you play another Digimon by an effect, this Digimon
//!         gets +3000 DP and gains ＜Security Attack +1＞ for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st12_10::PLAY_SISTERMON_FROM_HAND;

fn grant_blitz(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: iid }]))
}

fn play_sistermon_from_hand(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |argument_0| {
            sistermon_digimon(
                &argument_0,
                &crate::card_query::catalog::st12_10::NAME_CONTAINS_1,
            )
        },
        &PLAY_SISTERMON_FROM_HAND,
    )
}

fn on_played_by_effect(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "When you play ANOTHER Digimon by an effect": your play, and not Jesmon itself.
        if *player != ctx.controller || *iid == self_iid {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: self_iid.clone(),
            delta: 3000,
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![self_iid],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "ST12-10",
    name: "ジエスモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
                "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
                "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
                "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 Digimon card with [Sistermon] in its name from your hand without paying its memory cost.",
                "【アタック時】自分の手札から、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】從我方手牌中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方的手牌中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play another Digimon by an effect, this Digimon gets +3000 DP and gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【自分のターン】[ターンに1回]効果で他の自分のデジモンが登場したとき、このターンの間、このデジモンをDP+3000し、≪セキュリティアタック+1≫（このデジモンがチェックする枚数+1）を得る。",
                "【我方回合】［每回合1次］我方其他數碼寶貝因效果而登場時，在這個回合，此數碼寶貝的DP值+3000，並獲得《安全區攻擊+1》（此數碼寶貝進行確認的張數+1）。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝通过效果登场时，本回合中，此数码宝贝的DP+3000，并获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
                run: |ctx| grant_blitz(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_sistermon_from_hand(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_played_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED5: CardDef = CardDef {
        number: "T-RED5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static SISTER: CardDef = CardDef {
        number: "T-SISTER",
        name: "シスタモン テスト",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A cheap Digimon p0 can play to push memory across to the opponent's side.
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &RED5, &SISTER, &SEC, &CHEAP])
    }

    fn blitz_buff() -> Buff {
        Buff::rule(BuffKind::Keyword(Kw::Blitz), crate::DurationData::Permanent)
    }

    #[test]
    fn digivolving_grants_blitz() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 12;
        g.players[0].battle.push(stack_of(1, &["T-RED5"])); // Lv.5 red base
        g.players[0].hand = vec!["ST12-10".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert!(has_keyword(e.committed(), &reg, 1, Property::Blitz));
    }

    #[test]
    fn holding_blitz_does_not_hold_the_turn_open() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["ST12-10"]));
        g.players[0].hand = vec!["T-CHEAP".into()];
        g.players[1].deck = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().turn, 1);
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
        );
    }

    #[test]
    fn pass_ends_turn_when_a_digimon_holds_blitz() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = -1;
        let mut jes = stack_of(1, &["ST12-10"]);
        jes.buffs_mut().push(blitz_buff());
        g.players[0].battle.push(jes);
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.committed().turn, 1); // the turn ended despite the pending Blitz
    }

    #[test]
    fn no_blitz_means_the_turn_auto_ends() {
        // Regression guard for A7: without ＜Blitz＞, pushing memory across auto-ends the turn.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 1;
        g.players[0].battle.push(stack_of(1, &["T-RED5"])); // plain Digimon, no Blitz
        g.next_iid = 100;
        g.players[0].hand = vec!["T-CHEAP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // Turn handed over to p1.
        assert_eq!(e.committed().turn, 1);
    }

    #[test]
    fn when_attacking_plays_sistermon_then_played_by_effect_buffs_jesmon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["ST12-10"])); // Jesmon, unsuspended, not played
        g.next_iid = 100; // the played Sistermon gets a fresh iid (≠ Jesmon's iid 1)
        g.players[0].hand = vec!["T-SISTER".into()];
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        // Attack the player → [When Attacking] offers playing the Sistermon for free.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Gate: accept the "Play 1 Sistermon?" yes/no, then pick the sole candidate.

        // Play the Sistermon (candidate index 0) → effect-play → Jesmon's [Your Turn]
        // WhenPlayedByEffect fires: +3000 DP & ＜Security Attack +1＞.
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SISTER"))
        );
        // Jesmon got +3000 (12000 → 15000) for the turn.
        assert_eq!(effective_dp(c, &reg, 1), 15000);
        assert!(has_keyword(c, &reg, 1, Property::SecurityAttack(1)));
    }
}
