To obtain user input and then print the result as output, we need to bring the io input/output library into scope. //The io library comes from the standard library, known as std ;


By default, Rust has a set of items defined in the standard library that it brings into the scope of every program. This set is called the prelude, and you can see everything in it in the standard library documentation.
matlab ki pehle se hi rust me ek set of items defined he std library me , jisko vo scope me le jaat ahe harr programm k , isko prelude bolte h

string::new(), creates new instance of 'string'  it is a string type provided by the standard library that is a growable, UTF-8 encoded bit of text.

'::' means that 'new' is an associated function 
now what is an af(associated function)
+  af is a function implemented on a type , here "String" .
+ 'new' creates an empty , new type of the thing associated with , here . string
