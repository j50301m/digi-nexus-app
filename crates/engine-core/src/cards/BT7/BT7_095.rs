//! BT7-095 Blue Hawaii Death（ブルーハワイデス） — Blue Option, play cost 2.
//! Effect: [Main] For the turn, 1 of your Digimon gets +3000 DP and can also attack your opponent's
//!         unsuspended Digimon with no digivolution cards.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! Whole-card ownership: two boxes.
//!
//! References: §11-2-7, §13-1-8-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_095::BUFF_PICK;

fn main_buff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? else {
        return Ok(Outcome::Nothing); // no your-Digimon → nothing to do
    };
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: 3000,
            duration: Duration::ThisTurn,
        },
        Op::AllowAttackUnsuspended {
            iid: target,
            scope: AttackUnsuspendedScope::NoDigivolutionCards,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-095",
    name: "ブルーハワイデス",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] For the turn, 1 of your Digimon gets +3000 DP and can also attack your opponent's unsuspended Digimon with no digivolution cards.",
                "【メイン】このターンの間、自分のデジモン1体のDPを+3000し、そのデジモンは進化元を持たないアクティブ状態の相手のデジモンにもアタックできる。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+3000，且該數碼寶貝也可以攻擊對方未持有進化元活動狀態的數碼寶貝。",
                "【主要】本回合中，我方1只数码宝贝的DP+3000，且该数码宝贝也可以攻击对方没有进化源且处于活跃状态的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_buff(ctx),
        }),
        // [Security]: add this card to its owner's hand.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An UNSUSPENDED opponent Digimon with NO digivolution cards — a legal target via the permission.
    static FOE_BARE: CardDef = CardDef {
        number: "T-FB",
        name: "Barefoe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An under-card to give an opponent a digivolution card (so it is NOT a legal target).
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: buff a your-Digimon +3000 and let it attack an unsuspended bare opponent Digimon; then
    // verify the granted attack actually lands on that unsuspended-no-digivolution target.
    #[test]
    fn main_buffs_and_grants_attack_on_bare_unsuspended() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE_BARE, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3; // not turn 1, so the attacker isn't summoning-sick
        g.memory = 5;
        g.next_iid = 30;
        let mut me = inst(1, &["T-MINE"], false);
        me.entered_turn = 0; // played earlier; can attack
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-FB"], false)); // unsuspended, no digivolution cards
        g.players[1]
            .battle
            .push(inst(11, &["T-UND", "T-FB"], false)); // unsuspended but HAS a card
        g.players[0].hand = vec!["BT7-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            10000,
            "+3000 (7000 → 10000) for the turn"
        );
        // The permission opens an attack on the BARE unsuspended opponent (iid 10) but NOT the one
        // with a digivolution card (iid 11): only iid 10 should be a legal attack target.
        let acts = legal_actions(c, &reg).expect("board query settles");
        assert!(
            acts.contains(&Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10)
            }),
            "may attack the unsuspended no-digivolution-card opponent"
        );
        assert!(
            !acts.contains(&Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11)
            }),
            "may NOT attack the unsuspended opponent that HAS digivolution cards"
        );
    }

    // [Security]: the revealed card is added to its owner's hand (not trashed).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks; p0's revealed [Security] = this card
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-MINE"], false));
        g.players[0].security = vec!["BT7-095".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT7-095"),
            "the card was added to hand"
        );
        assert_eq!(c.players[0].hand.len(), hand_before + 1);
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT7-095"),
            "added to hand, not trashed"
        );
    }
}
