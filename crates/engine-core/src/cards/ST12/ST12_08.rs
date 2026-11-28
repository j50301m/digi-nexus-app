//! ST12-08 SaviorHuckmon（セイバーハックモン） — Red Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Dragonkin], Data.
//! Digivolve: 3 from a Lv.4 Red.
//! Effect: [When Digivolving] This Digimon may also attack your opponent's unsuspended Digimon for
//!         the turn.
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has [Royal Knight] in its traits,
//!            you may play 1 Digimon card with [Sistermon] in its name from your hand or trash
//!            without paying its memory cost.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st12_08::PLAY_SISTERMON;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::AllowAttackUnsuspended {
        iid,
        scope: AttackUnsuspendedScope::Any,
        duration: Duration::ThisTurn,
    }]))
}

fn inherited_when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Royal Knight] in its traits" — read the carrier's (top) traits.
    let is_rk = top_card_def(ctx.game, ctx.registry, iid)
        .is_some_and(|d| crate::card_query::catalog::st12_08::TRAIT_EXACT_1.matches(&d));
    if !is_rk {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |argument_0| {
            sistermon_digimon(
                &argument_0,
                &crate::card_query::catalog::st12_08::NAME_CONTAINS_1,
            )
        },
        &PLAY_SISTERMON,
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST12-08",
    name: "セイバーハックモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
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
    traits: &[crate::TypeTrait::DRAGONKIN],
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
                "[When Digivolving] This Digimon may also attack your opponent's unsuspended Digimon for the turn.",
                "【進化時】このターンの間、このデジモンはアクティブ状態の相手のデジモンにもアタックできる。",
                "【進化時】此回合內，此數碼寶貝也可攻擊對方活動狀態的數碼寶貝。",
                "【进化时】本回合中，此数码宝贝也可以攻击对方处于活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has [Royal Knight] in its traits, you may play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying its memory cost.",
                "【アタック時】［ターンに1回］このデジモンが特徴に「ロイヤルナイツ」を持つとき、自分の手札かトラッシュから、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］此數碼寶貝擁有「皇家騎士」特徵時，從我方的手牌或廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]当此数码宝贝拥有“皇家骑士”特征时，可以从我方的手牌或废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-RED4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Royal Knight carrier (Jesmon-like) for the inherited [When Attacking] test.
    static RK6: CardDef = CardDef {
        number: "T-RK6",
        name: "Royalナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &RED4, &OPP, &RK6, &SISTER, &SEC])
    }

    #[test]
    fn digivolving_lets_it_attack_an_unsuspended_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        // A Lv.4 red base from a previous turn (no summoning sickness) to digivolve onto.
        g.players[0].battle.push(stack_of(1, &["T-RED4"]));
        g.players[0].hand = vec!["ST12-08".into()];
        // Opponent's UNSUSPENDED Lv.4 (5000) — illegal target for a normal attacker.
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        // After digivolving, SaviorHuckmon (iid 1) may attack the unsuspended opponent Digimon.
        let acts = legal_actions(e.committed(), &reg).expect("board query settles");
        assert!(acts.contains(&Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        }));
    }

    #[test]
    fn normal_attacker_cannot_target_an_unsuspended_digimon() {
        // Regression guard for A3: without the grant, an unsuspended opponent Digimon is illegal.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-RED4"])); // plain attacker, no grant
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // unsuspended
        let acts = legal_actions(&g, &reg).expect("board query settles");
        assert!(!acts.contains(&Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        }));
    }

    #[test]
    fn inherited_plays_a_sistermon_from_trash_when_carrier_is_royal_knight() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // A Royal Knight carrier (iid 1) with SaviorHuckmon as a digivolution card; not played
        // this turn so it may attack.
        g.players[0].battle.push(stack_of(1, &["ST12-08", "T-RK6"]));
        g.next_iid = 100; // the played Sistermon gets a fresh iid (not colliding with iid 1)
        g.players[0].trash = vec!["T-SISTER".into()]; // a Sistermon to play for free
        g.players[1].security = vec!["T-SEC".into()]; // one security so the attack resolves
        let mut e = Engine::new(g, &reg);
        // Attack the player → [When Attacking] inherited fires (carrier is Royal Knight).
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Gate: accept the "Play 1 Sistermon?" yes/no, then pick the sole candidate.

        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        // The Sistermon is now on p0's field (played for free from the trash).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SISTER"))
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-SISTER"));
    }
}
