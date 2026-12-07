To obtain user input and then print the result as output, we need to bring the io input/output library into scope. //The io library comes from the standard library, known as std ;


By default, Rust has a set of items defined in the standard library that it brings into the scope of every program. This set is called the prelude, and you can see everything in it in the standard library documentation.
matlab ki pehle se hi rust me ek set of items defined he std library me , jisko vo scope me le jaat ahe harr programm k , isko prelude bolte h

string::new(), creates new instance of 'string'  it is a string type provided by the standard library that is a growable, UTF-8 encoded bit of text.

'::' means that 'new' is an associated function 
now what is an af(associated function)
+  af is a function implemented on a type , here "String" .
+ 'new' creates an empty , new type of the thing associated with , here . string



Rust is a statically typed language, which means that it must know the types of all variables at compile time.

two types of integer , signed and unsigned (i = signed , u = unsigned) , means , if its unsigne dyou can only asssign positive integers to em as its  "unsigned" , ,,signed = store both  :thumbs_up: emoji ,.. i dont hav eone ... 


that shi  is hard to understand 4 me 'You can write integer literals in any of the forms shown in Table 3-2. Note that number literals that can be multiple numeric types allow a type suffix, such as 57u8, to designate the type. Number literals can also use _ as a visual separator to make the number easier to read, such as 1_000, which will have the same value as if you had specified 1000.'


21. can put integer type after integer literals like 96u8 etc . also rust ignores the _ in literals (int) 
