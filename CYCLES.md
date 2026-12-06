# STEP 0 "Perplexity"
In the class when the prof first asked us what got us confused he used the word perplexity, I still associate that with "uniqueness" but I was just wrong since it just means that what is confusing to you, what clicks and what doesn't. 

Most of our class assignments were via Word docs so going to documentation through Git was good i guess. 

I first setup my environment on VScode from my cloned repo of the final, and ran each of the tests and some failed 
 

Below im going to attach my terminal output

## failures:
            engine::tests::bad_policy
            engine::tests::budget_wait
            engine::tests::gap
            engine::tests::wake
            tests::cpu_budget_limits_expensive_tasks
            tests::producer_follows_a_scheduled_arrival_time
            tests::workers_accept_tasks_when_arrivals_are_slower_than_processing

test result: FAILED. 10 passed; 7 failed; 1 ignored; 0 measured; 0 filtered out; finished in 2.00s


I started with the READme file, things were kinda weird at first but I read the whole thing and took notes on my Ipad which i think I might add to the repo as well. My first point of confusion came from is the job a resource?? would worker in this case be consired a thread. The junior dev approach is FIFO? Bro what about important jobs? Okay yes workers are the threads. Is each successful getting of a job adding one to the budget???


Jobs per run	1,000
Job kinds	Io (about 70%, cost 10) and Cpu (about 30%, cost 35)
Durations	Random, exponential, mean 200 ms, at least 1 ms
Arrivals	Random gaps, exponential, mean 20 ms; the first job is due at time zero
Workers	8
Budget	100 units

2 different jobs have different weights as there is a model cost, a job USES resources each job needs only one of the workers.


## STEP 1
What is the data? what is the problem asking you to fix or better??? what are some limitations, What are the constraints?
There is failure of tests happening from the junior dev's approach, my task is to fix the failing tests that I got from initially running and it seems to be that the other dev complaints seem to be true. 
If i run a test compare ur `Solution` against the clients `Baseline` on the same jobs:

```sh
cargo test --release compare_solution_with_baseline -- --ignored --nocapture
```
Im witing for every job (took a long time) aseline records: runs/1796526654608-26604 | Solution records: runs/1796526857560-26604
Same 1000 jobs | baseline 202.943 s | solution 202.949 s | time saved -0.00%
test tests::compare_solution_with_baseline ... ok       

so this is the base level, basically each job lasts like 200ms and there is a total of 1000. Basically the junior dev and the client's approach take about the ame time. I would assume my constraints to be basically a compilable approach as well asguaranteeing concurrency, one worker must not do all 1000 jobs.


These are some of my reference notes I take on my ipad
"https://notability.com/app/note/10c695eb-6e27-4c2a-8716-78cd33d3ad4f?utm_medium=note_share&utm_source=Copy%20Link&utm_content=iOS"
I think an account is required though so sign up to view them I didnt want to attach an extra file since you told us not to modify anything else

## STEP 2 BRAINSTORM
well in this case i think there needs to be a level of priority to each job some might be more important and need to be in a priority list but how do we figure out which job is more important than the other????
 Each job has a cost, a duration and a waiting period im gonna think back to my OS class and think of scheduling techniques one in use is already FIFO, but I recall also covering Priority SCheduling,  but I think we need a mix of scheduling techniques,i might be wrong but if we can somehow apply a policy that we state that certain CPU jobs need to fit first until the buidget is 70 percent full then apply IO jobs after? Would that be optimal? Im stuck here and I want to go ahead and apply this logic so I'm going to ask AI if this is a reasonable approach and let it "judge me": 

## STEP 2.1 WHAT AI judged me (consultation)
Short version: your policy would work, meaning it's valid under the spec and would probably beat FIFO. But it wouldn't be optimal, and the "70%" rule is the weak part.

What you got right ✅
You recognized FIFO is the problem. The README says "ur not gonna beat first come first served," and you didn't believe it. Good.
You knew to mix techniques. The best policy here is likely a combination of rules, not one textbook algorithm.
You noticed Cpu jobs need special handling. They aren't more important (the spec says both kinds run the same CPU loop), but they're harder to fit (35 vs. 10). Letting a Cpu job go when it fits is a smart instinct, because otherwise they can starve.
It's legal. The spec allows any order, as long as pop returns a job that fits or None.
Why it won't be optimal ❌

1. The 70% rule wastes workers. Do the math. 2 Cpu jobs use 70, so 30 is left, which fits only 3 Io jobs. That's 5 jobs running, with 3 of 8 workers idle, while Io jobs are waiting.

Both kinds take about 200 ms on average, so more jobs running at once = faster finish. Your rule optimizes "budget used," but the goal is "workers busy."

2. It ignores half your own data. You listed cost, duration and waiting time, then used only cost. Duration matters for the end of the run (long jobs saved for last create an idle tail), and waiting time is how you prevent starvation (aging).

3. Starvation in both directions. A fixed "Cpu first" rule can make Io jobs wait, and a "fill with Io" rule can make Cpu jobs wait. Neither part of your rule makes sure every job eventually gets its turn.

4. You can't measure it yet. Right now only one worker runs (Problem A), and the budget isn't counted until a job starts (Problem B). So "70% full" would be measured wrong. The bugs have to be fixed before any policy can be judged!

## 2.2 (feedback)
    Im going to add extra steps or multiple consultations because that's a good method for me to advance this, I read the feedback from AI with the context of the repo provided and see im still missing something for my next attempt I can say it would depend on how many cpu jobs are awaiting we can create a waiting time threshold to avoid starvation, when nothing else fits we stop?? I want to test this approach 


    The 8 workers are sharing channel (mutex), we needfor each thread to hold the mutex and get the job then release it while keeping mutex unlocked, we also want the other threads to be able to access the mutex we dont want it to "hog" the mutex for the duration of the job.



So next step is to fix "the budget goes over 100 when lots of jobs show up" not gonna lie following up on my approach I did get stuck here and have to ask AI(Google Gemini latest model) for assistance to implement a 


## Budget Problem
Gemini was able to provide me the structure of the syntax since the junior dev's code only was counting a job cost when the thread actually startd it not when the manager "dispatched". During this approach now the fic makes it so each job reserves its budget when the manager sends now it wont go over the 100 max.

## Jobs stop running after a pause

This is the last issue that people complain about the maanager at this state quits when everything had arrived but jobs KEEP coming in,from nothing waiting in the code the should stop function must also consider when the producer has given the signal


## Trials of runtime
I will now be doing trials to compare the runtime speed alongside the baseline

First Trial
Same 1000 jobs | baseline 43.014 s | solution 42.968 s | time saved +0.11%

Second Trial
Same 1000 jobs | baseline 43.184 s | solution 43.182 s | time saved +0.01%

Third Trial
Same 1000 jobs | baseline 38.111 s | solution 38.102 s | time saved +0.02%


## 2.3 Followup
I then hit another consulation point and asked gemini to judge my results and suggested 500ms threshold I can just change Starve_after value duration

500ms first trial 
Same 1000 jobs | baseline 40.090 s | solution 40.122 s | time saved -0.08%
500ms second trial
Same 1000 jobs | baseline 39.127 s | solution 39.055 s | time saved +0.18%
500ms third trial
Same 1000 jobs | baseline 42.165 s | solution 42.199 s | time saved -0.08%


Setting the hold for starving mode to false actually was detrimental to our results and gave me -3 + every case so I decided not to include them
The best result sat at 200ms it gave me no negative performance

Upon that consultation I also got assistance with my testcases for the changes my approach brought, those were sent to tests.rs, bnasically each checks for the three fixes that were applied. Even in class maketests were kind of a difficult part of the class to complete, especially it feels like reverse logic and im not proficcient at Rust therefore I did receive the strongest AI push in this section I would say its the most AI generated.

adding those 3 specific test cases made the amount of total test cases pass
test result: ok. 21 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.18s