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




## STEP 3 DISCLOSURE

Honestly the groupchat I made was getting frustrated, some had time earlier in the week some didnt I myself had a lot of commitment with Senior Design but some students had good insights Thomas had better performance than my program
### Thomas STEP 2:
Attempt: I started by looking at why multiple workers were not able to run jobs at the same time.

Consultation: With the help of ChatGPT, I understood that the mutex was being held while a worker was processing a job, which prevented other workers from receiving jobs.

Implementation: I changed the code so the mutex releases before the worker starts processing the job. This allowed multiple workers to run at the same time.

Cycle 2: Fixing Budget Reservation
Attempt: I worked on figuring out why the program was going over the budget limit of 100.

Consultation: I learned that the budget was being reserved when a job started instead of when it was dispatched.

Implementation: I changed the budget reservation so the budget is counted as soon as a job is dispatched. This helped prevent the program from exceeding the budget limit.

Cycle 3: Fixing Early Shutdown
Attempt: I looked at why the scheduler was stopping even though more jobs were still coming.

Consultation: I understood that an empty queue does not always mean that all the jobs have arrived.

Implementation: I changed the stopping condition so the scheduler waits until the producer is finished and the queue is empty before stopping. After fixing these three bugs, all 17 active original tests passed.

Cycle 4: Improving Scheduling
Attempt: I changed the pop function from FIFO scheduling to first-fit scheduling. Instead of waiting for the first job in the queue, the scheduler looks for another job that fits the available capacity. However, my first benchmark showed that this method was slower than Baseline.

Consultation: After reviewing the results with ChatGPT, I noticed that smaller IO jobs were using the available budget and leaving a lot of CPU jobs waiting toward the end. I tried prioritizing CPU jobs and then prioritizing longer CPU jobs, but both methods were still slower than Baseline in the benchmarks.

Implementation: I changed the pop function again to prioritize longer CPU jobs and reserve budget space for expensive jobs when needed. This allowed CPU jobs to start sooner instead of constantly being delayed by smaller jobs. My final benchmark showed an improvement of 5.65%.

Performance Experiments
Method	Baseline	Solution	Time Saved
First fit	42.946s	44.963s	-4.70%
CPU priority	40.465s	41.909s	-3.57%
Longest CPU jobs first	41.557s	43.661s	-5.06%
Reserved CPU capacity	38.324s	36.159s	+5.65%
The first three methods were slower than Baseline. My final method showed an improvement of 5.65%. Each comparison used matching workloads, but the workloads varied between experiments.

Cycle 5: Testing My Solution
Attempt: I wanted to make sure my changes worked correctly and did not cause any new problems.

Consultation: I reviewed what needed to be tested, including worker concurrency, budget reservation, scheduling, and making sure all jobs completed correctly.

Implementation: I added five of my own tests without changing the original client tests. After running all the tests with my final solution, I got 22 passed and 0 failed.

### Pedro's Approach
. Engagement
--Attempt 1-- I tried checking the Rust and Cargo versions as well as trying to run the tests in my Codespace but ran into issues as they resulted in "command not found" errors.

--Consult 1-- I quickly asked ChatGPT to find what I need to install for my extensions since I usually install extensions for java and dart projects.

--Implement 1--

I then set up my Codespace to able to get the rust program working.

--Attempt 2-- I ran cargo test --all-targets before making any changes to the original code.

Test Results: 10 Passed, 7 failed, 1 ignored.

--Attempt 3-- I ran cargo run --release to see how long the original program takes to complete all 1,000 jobs.

The results were:

Completed jobs: 1000/1000 Total completion time: 201.01 seconds Average wait time: 89342.03 ms Average turnaround time: 89542.94 ms Peak reserved slots: 8/8 Peak budget: 35/100 Final reserved slots: 0 Final budget: 0

Although the jobs were able to complete, the program did take a while to finish and only reached a peak budget of 35 our of 100.

--Attempt 4-- I tried running the comparison tests to see how the current solution performs against the baseline. However, the test was ignored and did not run.

-- Consultation 2-- I asked ChatGPT about the results from the tests and it did confirm that the jobs are executing one at a time instead of concurrently resulting in the long run time.

It also helped me run the comparison test by using --ignored flag

--Implementation 2-- I ran the comparison test cargo test --release compare_solution_with_baseline -- --ignored --nocapture

The results: Baseline: 211.193 seconds Solution: 211.181 seconds Time saved: 0.01% Test result: Passed

The results show that the current solution is barely any faster than the baseline.

## REFLECTION STEP 4
    Man this was such a hard assignment, I see the connections Professor Satzhan tried to get through us, this was to me the hardest most challenging problem we have ever had. I had experience with Operating systems in C and spefically topics like Concurrency, scheduling techniques, processes and threads from last fall and well also git control from software engineering 1 class. That class helped me become more exposed to those topics for this class but even then I was trying to bridge the gap and make those connections for this problem and It was just HARD without the use of AI. I had to consult AI over and over because i kept on getting stuck, my initial approach wasn't and even the one I went with to me I feel like there were betters out there. I know there are AI's that can provide you the best performance and even commit changes to the repo but I still wanted to feel in control even if I was steering the ship and wanted to persue a custom way. I'm not going to limit my connection to new data just for this assignment and say that I learned the most in just this project alone sure this project helped me understand real world applications of thread resource allocation but the class as a whole made me refresh on topics I had put in the back of my head or had put away in notes so this reflection is my course reflection not just final exam. I still wish we could have presented because i feel it would have made me understand better but I had a good time in this course. Getting back in topic, I do feel that maybe others had an easier time than me, but I do gotta say my approach was anti starvation which is really fair tradeoff. I would like to see this problem solved by perhaps the professor or whoever the author was just out of curiouisity, I want to see their performance. Again not everything was unfamiliar I recognized conditional variables, mutexes and threads for which were topics we got plenty of practice with in class but maybe we could have gotten a similar problem like this in class and split it into two class meeting times to better prepare and not be scared for the final haha. Overall, this was challenging but I understand why and its level of complexity
